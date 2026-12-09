import type { SourceFile } from './transfer/messages';

/** Lists the files from a file input, which gives paths when a folder was chosen. */
export function filesFromInput(input: HTMLInputElement): SourceFile[] {
    return [...(input.files ?? [])].map((file) => ({ path: file.webkitRelativePath || file.name, file }));
}

/** Lists dropped files, including the ones inside dropped folders. */
export async function filesFromDrop(data: DataTransfer): Promise<SourceFile[]> {
    // The browser empties `data` after the event, so read all of it before waiting for anything.
    const files = [...data.items].map((item) => {
        const entry = item.webkitGetAsEntry();
        const file = entry ? null : item.getAsFile();

        // Files dragged from some apps aren't on disk, so they have no entry.
        return entry ? filesFromEntry(entry) : Promise.resolve(file ? [{ path: file.name, file }] : []);
    });

    return (await Promise.all(files)).flat();
}

async function filesFromEntry(entry: FileSystemEntry): Promise<SourceFile[]> {
    if (entry.isFile) {
        const file = await new Promise<File>((resolve, reject) => {
            (entry as FileSystemFileEntry).file(resolve, reject);
        });
        return [{ path: entry.fullPath.replace(/^\//, ''), file }];
    }

    const reader = (entry as FileSystemDirectoryEntry).createReader();
    const files: SourceFile[] = [];
    for (;;) {
        // Each call returns only some of the entries, and none at the end.
        const batch = await new Promise<FileSystemEntry[]>((resolve, reject) => {
            reader.readEntries(resolve, reject);
        });
        if (batch.length === 0) {
            return files;
        }
        for (const child of batch) {
            files.push(...(await filesFromEntry(child)));
        }
    }
}

/** Adds files to a list, replacing the ones at the same path. */
export function mergeFiles(current: SourceFile[], added: SourceFile[]): SourceFile[] {
    const files = new Map([...current, ...added].map((source) => [source.path, source]));

    return [...files.values()];
}
