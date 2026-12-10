import type { Manifest } from './messages';

/** Where a file's bytes are in a share's encrypted content, which joins every file in order. */
export interface FileRange {
    /** The chunk that holds the file's first byte. */
    firstChunk: number;
    /** The encrypted bytes of every chunk that holds part of the file. */
    start: number;
    end: number;
    /** Plaintext bytes in the first chunk that come before the file. */
    skip: number;
}

/** Returns where `file` is, or `null` for an empty file, which takes no bytes. */
export function fileRange(
    files: Manifest['files'],
    file: number,
    encryptedSize: number,
    chunkSize: number,
    encryptedChunkSize: number,
): FileRange | null {
    const entry = files[file];
    if (!entry || entry.size === 0) {
        return null;
    }
    const offset = files.slice(0, file).reduce((total, { size }) => total + size, 0);
    const firstChunk = Math.floor(offset / chunkSize);
    const lastChunk = Math.floor((offset + entry.size - 1) / chunkSize);

    return {
        firstChunk,
        start: firstChunk * encryptedChunkSize,
        end: Math.min((lastChunk + 1) * encryptedChunkSize, encryptedSize),
        skip: offset - firstChunk * chunkSize,
    };
}
