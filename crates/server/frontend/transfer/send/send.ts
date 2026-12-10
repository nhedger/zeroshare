import { currentLocale, i18next } from '../../i18n';
import {
    checkDropboxKey,
    dropboxUploadToken,
    encryptedChunkSize,
    encryptedSize,
    OwnerToken,
    Sealer,
} from '../../wasm/zeroshare_wasm';
import { completeShare, createShare, deleteShare, showDropbox, signPart, type UploadedPart } from '../../lib/api';
import { Concurrency, Slots } from './concurrency';
import { Sealers } from './sealers';
import type { Report, SendOptions, SourceFile } from '../messages';
import { isTransient, retryAfter, retrying, TransientError } from '../retry';

/** How often an upload reports its stats, for nerd mode. */
const STATS_INTERVAL = 500;

/** The server's limit, from crates/protocol. */
const MAX_MANIFEST_LENGTH = 1024 * 1024;

export async function send(options: SendOptions, report: (report: Report) => void, signal: AbortSignal): Promise<void> {
    const manifest = { files: options.files.map(({ path, file }) => ({ path, size: file.size })) };
    const plaintextSize = manifest.files.reduce((total, file) => total + file.size, 0);
    const size = Number(encryptedSize(BigInt(plaintextSize)));

    const sealer = new Sealer(BigInt(plaintextSize), options.passphrase ?? undefined);
    const sealedManifest = sealer.sealManifest(JSON.stringify(manifest));
    if (sealedManifest.length > MAX_MANIFEST_LENGTH) {
        throw new Error(i18next.t('errors.tooManyFiles'));
    }

    let uploadToken = options.uploadToken;
    let dropbox = {};
    let notifies = false;
    if (options.dropbox) {
        // The server sends the key, and the link proves that it's the dropbox owner's.
        uploadToken = dropboxUploadToken(options.dropbox.fragment);
        const details = await showDropbox(options.dropbox.id, uploadToken, signal);
        checkDropboxKey(options.dropbox.fragment, details.public_key);
        dropbox = { dropbox: options.dropbox.id, sealed_secret: sealer.sealTo(details.public_key) };
        notifies = details.notifies;
    }

    const owner = new OwnerToken();
    const ownerToken = owner.token();
    const share = await createShare(
        {
            manifest: sealedManifest,
            size,
            access_hash: sealer.accessHash(),
            owner_hash: owner.hash(),
            expires_in: options.expiresIn,
            max_downloads: options.maxDownloads,
            ...(options.title ? { title: options.title } : {}),
            ...(options.email ? { email: options.email, locale: currentLocale() } : {}),
            ...dropbox,
        },
        uploadToken,
        signal,
    );

    try {
        const parts = await upload(new Source(options.files), sealer, share.id, ownerToken, {
            size,
            partSize: share.part_size,
            report,
            signal,
        });
        await completeShare(share.id, ownerToken, parts, signal);
    } catch (error) {
        // The server removes unfinished uploads itself if this fails.
        await deleteShare(share.id, ownerToken).catch(() => undefined);
        throw error;
    }

    report({
        type: 'sent',
        id: share.id,
        fragment: sealer.fragment(),
        ownerToken,
        expiresAt: share.expires_at,
        notifies,
        emailPending: share.email_pending,
    });
}

interface Upload {
    size: number;
    partSize: number;
    report: (report: Report) => void;
    signal: AbortSignal;
}

/** Reads parts in order, and seals and uploads as many of them at a time as speeds things up. */
async function upload(
    source: Source,
    sealer: Sealer,
    id: string,
    owner: string,
    { size, partSize, report, signal: cancelled }: Upload,
): Promise<UploadedPart[]> {
    if (partSize <= 0 || partSize % encryptedChunkSize() !== 0) {
        throw new Error(i18next.t('errors.unsupportedPartSize'));
    }
    // One part failing stops the others.
    const failed = new AbortController();
    const signal = AbortSignal.any([cancelled, failed.signal]);
    const sent = new Map<number, number>();
    const uploaded: UploadedPart[] = [];
    // Parts in memory, from reading them until they're uploaded, and those of them being sealed.
    const active = new Set<Promise<void>>();
    const sealing = new Set<Promise<unknown>>();
    const concurrency = new Concurrency(partSize);
    const uploads = new Slots(() => concurrency.limit);
    const sealers = new Sealers(sealer.contentKey(), sealer.chunkCount());
    const chunksPerPart = partSize / encryptedChunkSize();
    const counts = { uploading: 0, sealing: 0, partsDone: 0, retries: 0 };
    const reportStats = () =>
        report({
            type: 'upload-stats',
            stats: {
                ...counts,
                ...sealers.stats(),
                connections: concurrency.limit,
                maxConnections: concurrency.max,
                partsTotal: Math.ceil(size / partSize),
                partSize,
            },
        });
    const statsTimer = setInterval(reportStats, STATS_INTERVAL);

    const uploadPart = async (number: number, body: Uint8Array<ArrayBuffer>) => {
        // Retries send the same ciphertext. Encrypting again could reuse a nonce for different data.
        counts.uploading += 1;
        const etag = await retrying(signal, async () => {
            try {
                return await put(await signPart(id, owner, number, signal), body, signal, (bytes) => {
                    sent.set(number, bytes);
                    report({ type: 'progress', done: [...sent.values()].reduce((a, b) => a + b, 0), total: size });
                });
            } catch (error) {
                if (error instanceof TransientError) {
                    concurrency.struggled();
                    counts.retries += 1;
                }
                throw error;
            }
        }).finally(() => (counts.uploading -= 1));
        counts.partsDone += 1;
        concurrency.uploaded(body.length);
        uploaded.push({ number, etag });
    };

    try {
        for (let number = 1, offset = 0; offset < size; number += 1, offset += partSize) {
            const plan = sealer.nextPart(chunksPerPart);
            const { firstChunk } = plan;
            const plaintext = await readPart(source, plan.size);
            plan.free();
            signal.throwIfAborted();
            // Nothing may be waiting for this part when it fails, so the signal carries the error.
            counts.sealing += 1;
            const sealed: Promise<Uint8Array<ArrayBuffer>> = sealers.seal(firstChunk, plaintext).finally(() => {
                counts.sealing -= 1;
                sealing.delete(sealed);
            });
            sealing.add(sealed);
            const task = sealed
                .then((body) => uploads.run(signal, () => uploadPart(number, body)))
                .catch((error: unknown) => failed.abort(error))
                .finally(() => active.delete(task));
            active.add(task);
            // Encryption runs ahead of uploads, as far as the helpers and the memory budget allow.
            while (active.size >= concurrency.max || sealing.size >= sealers.capacity()) {
                await Promise.race([...active, ...sealing]).catch(() => undefined);
            }
        }
        if ((await source.read(1)).length > 0) {
            throw new Error(i18next.t('errors.filesChanged'));
        }
        await Promise.all(active);
        signal.throwIfAborted();
    } catch (error) {
        failed.abort(error);
        await Promise.all(active);
        throw error;
    } finally {
        clearInterval(statsTimer);
        reportStats();
        sealers.close();
    }

    return uploaded.sort((a, b) => a.number - b.number);
}

/** Reads a part's plaintext into a plain buffer, which moves to the helper that seals it. */
async function readPart(source: Source, size: number): Promise<Uint8Array<ArrayBuffer>> {
    const plaintext = await source.read(size);
    if (plaintext.length !== size) {
        throw new Error(i18next.t('errors.filesChanged'));
    }

    return plaintext as Uint8Array<ArrayBuffer>;
}

/** Uploads to a presigned URL and returns the ETag. `fetch` can't report upload progress. */
function put(
    url: string,
    body: Uint8Array<ArrayBuffer>,
    signal: AbortSignal,
    onProgress: (bytes: number) => void,
): Promise<string> {
    return new Promise((resolve, reject) => {
        signal.throwIfAborted();
        const request = new XMLHttpRequest();
        const abort = () => request.abort();
        signal.addEventListener('abort', abort, { once: true });

        request.upload.onprogress = (event) => onProgress(event.loaded);
        request.onload = () => {
            if (isTransient(request.status)) {
                const wait = retryAfter(request.getResponseHeader('retry-after'));
                reject(new TransientError(i18next.t('errors.storageBusy'), wait));
            } else if (request.status >= 300) {
                reject(new Error(i18next.t('errors.storageRefusedUpload', { status: request.status })));
            } else {
                const etag = request.getResponseHeader('etag');
                if (etag === null) {
                    reject(new Error(i18next.t('errors.missingEtag')));
                } else {
                    onProgress(body.length);
                    resolve(etag);
                }
            }
        };
        request.onerror = () => reject(new TransientError(i18next.t('errors.uploadInterrupted')));
        request.onabort = () => reject(signal.reason as Error);
        request.onloadend = () => signal.removeEventListener('abort', abort);

        request.open('PUT', url);
        request.send(body);
    });
}

/** Reads files one after another, as if they were a single file. */
export class Source {
    private index = 0;
    private offset = 0;

    constructor(private readonly files: SourceFile[]) {}

    /** Reads the next `size` bytes, or fewer at the end. */
    async read(size: number): Promise<Uint8Array> {
        const buffer = new Uint8Array(size);
        let filled = 0;
        while (filled < size) {
            const source = this.files[this.index];
            if (!source) {
                break;
            }
            const slice = source.file.slice(this.offset, this.offset + size - filled);
            if (slice.size === 0) {
                this.index += 1;
                this.offset = 0;
                continue;
            }
            buffer.set(await readSlice(slice, source.path), filled);
            filled += slice.size;
            this.offset += slice.size;
        }

        return buffer.subarray(0, filled);
    }
}

async function readSlice(slice: Blob, path: string): Promise<Uint8Array> {
    try {
        return new Uint8Array(await slice.arrayBuffer());
    } catch {
        throw new Error(i18next.t('errors.cantRead', { path }));
    }
}
