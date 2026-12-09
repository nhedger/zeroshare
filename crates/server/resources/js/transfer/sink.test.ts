import { expect, test } from 'vite-plus/test';
import { fileSink } from './sink';

/** Stores files in memory. `write` can stand in for a browser's own behavior. */
function fakeFolder(write?: (bytes: Uint8Array) => number) {
    const files = new Map<string, number[]>();
    const folder = {
        getFileHandle(name: string) {
            const content: number[] = [];
            files.set(name, content);
            return Promise.resolve({
                name,
                getFile: () => Promise.resolve(new Blob([new Uint8Array(content)])),
                createSyncAccessHandle: () =>
                    Promise.resolve({
                        write(bytes: Uint8Array, { at }: { at: number }) {
                            const count = write?.(bytes) ?? bytes.length;
                            content.splice(at, count, ...bytes.subarray(0, count));
                            return count;
                        },
                        flush: () => undefined,
                        close: () => undefined,
                    }),
            });
        },
        removeEntry(name: string) {
            files.delete(name);
            return Promise.resolve();
        },
    };

    return { files, folder: folder as unknown as FileSystemDirectoryHandle };
}

test('splits a download into pieces and joins them again', async () => {
    const { files, folder } = fakeFolder();
    const sink = fileSink(folder, 4);

    await sink.write(new Uint8Array([1, 2, 3]));
    await sink.write(new Uint8Array([4, 5, 6, 7, 8, 9]));

    expect([...files.values()]).toEqual([[1, 2, 3, 4], [5, 6, 7, 8], [9]]);
    const joined = await (await sink.finish()).arrayBuffer();
    expect([...new Uint8Array(joined)]).toEqual([1, 2, 3, 4, 5, 6, 7, 8, 9]);
});

test('continues after a short write', async () => {
    const { folder } = fakeFolder((bytes) => Math.min(bytes.length, 2));
    const sink = fileSink(folder, 4);

    await sink.write(new Uint8Array([1, 2, 3, 4, 5]));

    expect((await sink.finish()).size).toBe(5);
});

test('fails when the browser returns an error as a count', async () => {
    // What Chromium returns for -8, its "no space" error.
    const { files, folder } = fakeFolder(() => 4294967288);
    const sink = fileSink(folder);

    await expect(sink.write(new Uint8Array([1]))).rejects.toThrow('ran out of space');
    await sink.discard();
    expect(files.size).toBe(0);
});

test('fails when bytes are missing at the end', async () => {
    const { files, folder } = fakeFolder();
    const sink = fileSink(folder);
    await sink.write(new Uint8Array([1, 2]));

    files.get('0')?.pop();

    await expect(sink.finish()).rejects.toThrow('didn’t store the whole download');
});
