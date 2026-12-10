import { i18next } from '../i18n';
import { makeZip, predictLength } from 'client-zip';
import { chunkSize, encryptedChunkSize, Opener } from '../wasm/zeroshare_wasm';
import { showShare, startDownload } from './api';
import { ByteReader } from './byte-reader';
import type { Manifest, Report, Request } from './messages';
import { fileRange } from './ranges';
import { isTransient, Retries, retryAfter, TransientError } from './retry';
import { openSink, type Sink } from './sink';
import { openStreamSink } from './stream-sink';

type Reporter = (report: Report) => void;

/** A share whose manifest has been decrypted. */
export class OpenShare {
    /** What this visit has received isn't counted against the share's downloads again. */
    private readonly visit = crypto.randomUUID();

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
            size: details.size,
            bytesLeft: details.bytes_left,
        });

        return new OpenShare(id, fragment, passphrase, opener, details.manifest, details.size, manifest);
    }

    /** Downloads and decrypts one file, or everything: a single file as it is, or several as a ZIP. */
    async download(
        path: string | null,
        report: Reporter,
        ask: (request: Request) => void,
        signal: AbortSignal,
    ): Promise<void> {
        if (path !== null) {
            return this.downloadFile(path, report, ask, signal);
        }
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
            const download = await startDownload(this.id, opener.accessToken(), this.visit, null, signal);
            report({ type: 'download-started', bytesLeft: download.bytes_left });
            const content = new ByteReader(decrypt(resumable(download.url, signal), opener, this.size, report, signal));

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

    /** Downloads the chunks that hold one file, and decrypts the file from them. */
    private async downloadFile(
        path: string,
        report: Reporter,
        ask: (request: Request) => void,
        signal: AbortSignal,
    ): Promise<void> {
        const index = this.manifest.files.findIndex((file) => file.path === path);
        const file = this.manifest.files[index];
        if (!file) {
            throw new Error(i18next.t('errors.noFiles'));
        }
        const name = baseName(path);
        const range = fileRange(this.manifest.files, index, this.size, chunkSize(), encryptedChunkSize());
        const sink = (await streamToBrowser(name, file.size, ask, signal)) ?? (await openSink(file.size));
        try {
            if (range) {
                const opener = this.takeOpener();
                opener.seek(BigInt(range.firstChunk));
                const access = opener.accessToken();
                const download = await startDownload(this.id, access, this.visit, range, signal);
                report({ type: 'download-started', bytesLeft: download.bytes_left });
                // A dropped connection resumes with a URL for the rest, which this visit already has.
                const { id, visit } = this;
                const { end } = range;
                const first = range.start;
                async function* source(received: number) {
                    const start = first + received;
                    const rest = { start, end };
                    const { url } = received === 0 ? download : await startDownload(id, access, visit, rest, signal);
                    yield* fetchFrom(url, `bytes=${start}-${end - 1}`, signal);
                }
                const content = new ByteReader(decrypt(source, opener, range.end - range.start, report, signal));
                for await (const bytes of content.take(range.skip)) {
                    void bytes;
                }
                for await (const bytes of content.take(file.size)) {
                    await sink.write(bytes);
                }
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

/** Fetches encrypted bytes from `received` on, so a download can resume where it stopped. */
type Source = (received: number) => AsyncGenerator<Uint8Array>;

/** Fetches everything from one URL, resuming with a range of its own. */
function resumable(url: string, signal: AbortSignal): Source {
    return (received) => fetchFrom(url, received > 0 ? `bytes=${received}-` : null, signal);
}

/** Downloads and decrypts `size` encrypted bytes, resuming where it stopped when the connection drops. */
async function* decrypt(
    source: Source,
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
            for await (const bytes of source(received)) {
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

async function* fetchFrom(url: string, range: string | null, signal: AbortSignal): AsyncGenerator<Uint8Array> {
    const interrupted = () => {
        signal.throwIfAborted();
        return new TransientError(i18next.t('errors.downloadInterrupted'));
    };

    const response = await fetch(url, {
        signal,
        credentials: 'omit',
        cache: 'no-store',
        headers: range ? { range } : {},
    }).catch(() => {
        throw interrupted();
    });
    if (isTransient(response.status)) {
        const wait = retryAfter(response.headers.get('retry-after'));
        throw new TransientError(i18next.t('errors.storageBusy'), wait);
    }
    if (!response.ok || !response.body || (range && response.status !== 206)) {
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
