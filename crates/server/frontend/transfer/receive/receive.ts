import { i18next } from '../../i18n';
import { makeZip, predictLength } from 'client-zip';
import { encryptedChunkSize, Opener } from '../../wasm/zeroshare_wasm';
import { showShare, startDownload } from '../../lib/api';
import type { Manifest, Report, Request } from '../messages';
import { isTransient, Retries, retryAfter, TransientError } from '../retry';
import { openSink, type Sink } from './sink';
import { openStreamSink } from './stream-sink';

type Reporter = (report: Report) => void;

/** A share whose manifest has been decrypted. */
export class OpenShare {
    private constructor(
        private readonly id: string,
        private readonly fragment: string,
        private readonly passphrase: string | null,
        private opener: Opener,
        private readonly sealedManifest: string,
        private readonly size: number,
        private readonly manifest: Manifest,
    ) {}

    static async open(
        id: string,
        fragment: string,
        passphrase: string | null,
        report: Reporter,
        signal: AbortSignal,
    ): Promise<OpenShare> {
        const opener = new Opener(fragment, passphrase ?? undefined);
        const details = await showShare(id, opener.accessToken(), signal);
        const manifest = JSON.parse(opener.openManifest(details.manifest, BigInt(details.size))) as Manifest;
        report({
            type: 'opened',
            manifest,
            title: details.title ?? null,
            expiresAt: details.expires_at,
            downloadsLeft: details.downloads_left,
        });

        return new OpenShare(id, fragment, passphrase, opener, details.manifest, details.size, manifest);
    }

    /** Downloads and decrypts everything: a single file as it is, or several as a ZIP. */
    async download(report: Reporter, ask: (request: Request) => void, signal: AbortSignal): Promise<void> {
        const [first, ...rest] = this.manifest.files;
        if (!first) {
            throw new Error(i18next.t('errors.noFiles'));
        }
        const single = rest.length === 0;
        const outputSize = single
            ? first.size
            : Number(predictLength(this.manifest.files.map(({ path, size }) => ({ name: path, size }))));

        const name = single ? baseName(first.path) : `${commonFolder(this.manifest) ?? `zeroshare-${this.id}`}.zip`;

        // Anything that can fail locally should fail before this uses up a download.
        const sink = (await streamToBrowser(name, outputSize, ask, signal)) ?? (await openSink(outputSize));
        try {
            const opener = this.takeOpener();
            const url = await startDownload(this.id, opener.accessToken(), signal);
            report({ type: 'download-started' });
            const content = new ByteReader(decrypt(url, opener, this.size, report, signal));

            if (single) {
                for await (const bytes of content.take(first.size)) {
                    await sink.write(bytes);
                }
            } else {
                for await (const bytes of streamOf(makeZip(this.zipEntries(content)))) {
                    await sink.write(bytes);
                }
            }
            // The last chunk proves that nothing is missing, even when there are no bytes left to read.
            await content.expectEnd();
            if (!opener.isFinished()) {
                throw new Error(i18next.t('errors.downloadEndedEarly'));
            }
            report({ type: 'downloaded', name, file: await sink.finish() });
        } catch (error) {
            await sink.discard().catch(() => undefined);
            throw error;
        }
    }

    /** An opener decrypts the content once, so another attempt needs a new one. */
    private takeOpener(): Opener {
        const opener = this.opener;
        this.opener = new Opener(this.fragment, this.passphrase ?? undefined);
        this.opener.openManifest(this.sealedManifest, BigInt(this.size));

        return opener;
    }

    private *zipEntries(content: ByteReader) {
        const lastModified = new Date();
        for (const { path, size } of this.manifest.files) {
            yield { name: path, size, lastModified, input: content.take(size) };
        }
    }
}

/** Includes installing the service worker on someone's first visit. */
const STREAM_TIMEOUT = 8000;

/**
 * Safari, and every browser on iOS. While it asks whether to allow a download, WebKit keeps
 * requesting more of it, and holds all of that in memory.
 */
const IS_WEBKIT = /AppleWebKit/.test(navigator.userAgent) && !/Chrom(e|ium)\//.test(navigator.userAgent);

/** Has the browser save the download while it's decrypted, if it can. */
async function streamToBrowser(
    name: string,
    size: number,
    ask: (request: Request) => void,
    signal: AbortSignal,
): Promise<Sink | null> {
    if (IS_WEBKIT) {
        return null;
    }
    const { port1, port2 } = new MessageChannel();
    ask({ type: 'save-stream', name, size, port: port2 });

    return openStreamSink(port1, { signal, keepAlive: () => ask({ type: 'keep-alive' }), timeout: STREAM_TIMEOUT });
}

/** Downloads and decrypts the content, resuming where it stopped when the connection drops. */
async function* decrypt(
    url: string,
    opener: Opener,
    size: number,
    report: Reporter,
    signal: AbortSignal,
): AsyncGenerator<Uint8Array> {
    const chunk = new Uint8Array(encryptedChunkSize());
    const retries = new Retries(signal);
    let filled = 0;
    let received = 0;

    while (received < size) {
        try {
            for await (const bytes of fetchFrom(url, received, signal)) {
                retries.reset();
                received += bytes.length;
                if (received > size) {
                    throw new Error(i18next.t('errors.storedContentTooLong'));
                }
                for (let offset = 0; offset < bytes.length;) {
                    const part = bytes.subarray(offset, offset + chunk.length - filled);
                    chunk.set(part, filled);
                    filled += part.length;
                    offset += part.length;
                    if (filled === chunk.length) {
                        yield opener.openChunk(chunk);
                        filled = 0;
                    }
                }
                report({ type: 'progress', done: received, total: size });
            }
            if (received < size) {
                throw new TransientError(i18next.t('errors.downloadKeepsEnding'));
            }
        } catch (error) {
            await retries.wait(error);
        }
    }
    if (filled > 0) {
        yield opener.openChunk(chunk.subarray(0, filled));
    }
}

async function* fetchFrom(url: string, offset: number, signal: AbortSignal): AsyncGenerator<Uint8Array> {
    const interrupted = () => {
        signal.throwIfAborted();
        return new TransientError(i18next.t('errors.downloadInterrupted'));
    };

    const response = await fetch(url, {
        signal,
        credentials: 'omit',
        cache: 'no-store',
        headers: offset > 0 ? { range: `bytes=${offset}-` } : {},
    }).catch(() => {
        throw interrupted();
    });
    if (isTransient(response.status)) {
        const wait = retryAfter(response.headers.get('retry-after'));
        throw new TransientError(i18next.t('errors.storageBusy'), wait);
    }
    if (!response.ok || !response.body || (offset > 0 && response.status !== 206)) {
        throw new Error(i18next.t('errors.storageRefusedDownload', { status: response.status }));
    }

    const reader = response.body.getReader();
    try {
        for (;;) {
            const { done, value } = await reader.read().catch(() => {
                throw interrupted();
            });
            if (done) {
                return;
            }
            yield value;
        }
    } finally {
        await reader.cancel().catch(() => undefined);
    }
}

/** Safari can't iterate over streams directly. */
async function* streamOf(stream: ReadableStream<Uint8Array>): AsyncGenerator<Uint8Array> {
    const reader = stream.getReader();
    for (;;) {
        const { done, value } = await reader.read();
        if (done) {
            return;
        }
        yield value;
    }
}

function baseName(path: string): string {
    return path.slice(path.lastIndexOf('/') + 1);
}

/** Returns the folder that holds every file, if there is one. */
function commonFolder(manifest: Manifest): string | null {
    const [folder, ...others] = new Set(
        manifest.files.map(({ path }) => (path.includes('/') ? path.slice(0, path.indexOf('/')) : '')),
    );

    return folder && others.length === 0 ? folder : null;
}

/** Cuts a stream of bytes into pieces of known sizes, such as files that were joined together. */
export class ByteReader {
    private rest: Uint8Array = new Uint8Array();

    constructor(private readonly source: AsyncIterator<Uint8Array>) {}

    /** Reads exactly the next `size` bytes. Finish with one piece before taking another. */
    async *take(size: number): AsyncGenerator<Uint8Array<ArrayBuffer>> {
        for (let left = size; left > 0;) {
            if (this.rest.length === 0) {
                const { done, value } = await this.source.next();
                if (done) {
                    throw new Error(i18next.t('errors.contentEndedEarly'));
                }
                this.rest = value;
                continue;
            }
            const piece = this.rest.subarray(0, left);
            this.rest = this.rest.subarray(piece.length);
            left -= piece.length;
            yield piece as Uint8Array<ArrayBuffer>;
        }
    }

    /** Reads to the end, and fails if there are bytes left. */
    async expectEnd(): Promise<void> {
        while (this.rest.length === 0) {
            const { done, value } = await this.source.next();
            if (done) {
                return;
            }
            this.rest = value;
        }
        throw new Error(i18next.t('errors.contentTooLong'));
    }
}
