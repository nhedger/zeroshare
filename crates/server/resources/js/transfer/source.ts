import type { SourceFile } from './messages';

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
        throw new Error(`Can't read ${path}. It may have been changed, moved or deleted since you chose it.`);
    }
}
