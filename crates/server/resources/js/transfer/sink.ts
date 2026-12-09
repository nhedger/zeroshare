/** Somewhere to put a decrypted download until the browser saves it. */
export interface Sink {
    write(bytes: Uint8Array): Promise<void>;
    /** Returns the file, or `null` if the browser has saved it already. */
    finish(): Promise<Blob | null>;
    discard(): Promise<void>;
}

/** A sink that stores the download, for the page to save once it's complete. */
export interface StoredSink extends Sink {
    finish(): Promise<Blob>;
}

const FOLDER = 'downloads';

/** Browsers limit a tab's memory, so refuse early rather than crash near the end. */
const MAX_MEMORY = 1024 ** 3;

/**
 * Opens a file in the browser's private storage, so that large downloads don't have to fit in
 * memory. Some private windows have no such storage, and get a sink in memory.
 */
export async function openSink(size: number): Promise<StoredSink> {
    let folder: FileSystemDirectoryHandle;
    try {
        const root = await navigator.storage.getDirectory();
        folder = await root.getDirectoryHandle(FOLDER, { create: true });
    } catch {
        if (size > MAX_MEMORY) {
            throw new Error(
                'This window can’t store a download this large. Open the link in a regular, non-private window, or use the command-line client.',
            );
        }
        return memorySink();
    }
    await removeAbandoned(folder);

    const { quota, usage } = await navigator.storage.estimate();
    if (quota !== undefined && size > quota - (usage ?? 0)) {
        throw new Error(
            'This browser can’t store a download this large. Free up disk space, or use the command-line client.',
        );
    }

    const name = crypto.randomUUID();
    await holdLock(name);

    return fileSink(await folder.getDirectoryHandle(name, { create: true }));
}

/** Writes to a folder in pieces, because Chromium can't write more than 2,000 MiB to a file this way. */
export function fileSink(folder: FileSystemDirectoryHandle, pieceSize = 1024 ** 3): StoredSink {
    const pieces: FileSystemFileHandle[] = [];
    let current: FileSystemSyncAccessHandle | null = null;
    let position = 0;
    let total = 0;

    const closeCurrent = () => {
        current?.flush();
        current?.close();
        current = null;
    };
    const nextPiece = async () => {
        closeCurrent();
        const handle = await folder.getFileHandle(String(pieces.length), { create: true });
        pieces.push(handle);
        position = 0;

        return (current = await handle.createSyncAccessHandle());
    };

    return {
        async write(bytes) {
            for (let written = 0; written < bytes.length;) {
                const file = current && position < pieceSize ? current : await nextPiece();
                const rest = bytes.subarray(written, written + pieceSize - position);
                const count = file.write(rest, { at: position });
                // Chromium returns some errors as huge counts instead of throwing them.
                if (count <= 0 || count > rest.length) {
                    throw new Error('The browser ran out of space for this download.');
                }
                written += count;
                position += count;
                total += count;
            }
        },
        async finish() {
            closeCurrent();
            const file = new Blob(await Promise.all(pieces.map((piece) => piece.getFile())));
            if (file.size !== total) {
                throw new Error('The browser didn’t store the whole download.');
            }
            return file;
        },
        async discard() {
            current?.close();
            current = null;
            for (const { name } of pieces) {
                await folder.removeEntry(name);
            }
        },
    };
}

function memorySink(): StoredSink {
    let parts: BlobPart[] = [];

    return {
        write(bytes) {
            parts.push(bytes.slice());
            return Promise.resolve();
        },
        finish: () => Promise.resolve(new Blob(parts)),
        discard() {
            parts = [];
            return Promise.resolve();
        },
    };
}

/** Holds a lock until this worker ends, which tells other tabs that its files are in use. */
function holdLock(name: string): Promise<void> {
    return new Promise((resolve, reject) => {
        navigator.locks
            .request(name, () => {
                resolve();
                return new Promise<never>(() => undefined);
            })
            .catch(reject);
    });
}

/** Deletes the decrypted downloads that closed tabs left behind. */
async function removeAbandoned(folder: FileSystemDirectoryHandle): Promise<void> {
    for await (const name of folder.keys()) {
        await navigator.locks.request(name, { ifAvailable: true }, async (lock) => {
            if (lock) {
                await folder.removeEntry(name, { recursive: true }).catch(() => undefined);
            }
        });
    }
}

/** Deletes abandoned downloads as soon as someone returns, rather than only at their next download. */
export async function cleanUp(): Promise<void> {
    const root = await navigator.storage.getDirectory();
    await removeAbandoned(await root.getDirectoryHandle(FOLDER));
}
