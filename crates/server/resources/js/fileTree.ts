/** A file to show in a tree, by its path inside the share, such as `photos/2024/beach.jpg`. */
export interface TreeFile {
    path: string;
    size: number;
}

export interface Folder {
    /** Its name, or several joined by `/` where folders hold nothing but one folder each. */
    name: string;
    path: string;
    folders: Folder[];
    files: (TreeFile & { name: string })[];
    /** Bytes and files inside it, at any depth. */
    size: number;
    count: number;
}

const byName = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' }).compare;

/** Sorts files into folders by their paths: folders first, then files, each in natural order. */
export function buildTree(files: TreeFile[]): Folder {
    const root: Folder = { name: '', path: '', folders: [], files: [], size: 0, count: 0 };
    const folders = new Map<string, Folder>([['', root]]);
    for (const file of files) {
        const parts = file.path.split('/');
        let parent = root;
        let path = '';
        for (const name of parts.slice(0, -1)) {
            path = path ? `${path}/${name}` : name;
            let folder = folders.get(path);
            if (!folder) {
                folder = { name, path, folders: [], files: [], size: 0, count: 0 };
                folders.set(path, folder);
                parent.folders.push(folder);
            }
            parent = folder;
        }
        parent.files.push({ ...file, name: parts.at(-1) ?? file.path });
    }

    return finish(root);
}

/** Adds up sizes, sorts, and joins chains of lone folders, as in `a/b/c`. */
function finish(folder: Folder): Folder {
    let current = folder;
    // The root keeps its own name, so a share of one folder still shows it.
    while (current.path !== '' && current.files.length === 0 && current.folders.length === 1) {
        const [only] = current.folders as [Folder];
        current = { ...only, name: `${current.name}/${only.name}` };
    }
    current.folders = current.folders.map(finish).sort((a, b) => byName(a.name, b.name));
    current.files.sort((a, b) => byName(a.name, b.name));
    current.size =
        current.folders.reduce((sum, child) => sum + child.size, 0) +
        current.files.reduce((sum, file) => sum + file.size, 0);
    current.count = current.folders.reduce((sum, child) => sum + child.count, 0) + current.files.length;

    return current;
}

/** Every file's path inside a folder, at any depth. */
export function pathsIn(folder: Folder): string[] {
    return [...folder.files.map((file) => file.path), ...folder.folders.flatMap(pathsIn)];
}
