import { describe, expect, test } from 'vite-plus/test';
import { buildTree, type Folder, pathsIn } from './FileTree';

const files = [
    { path: 'notes.txt', size: 1 },
    { path: 'photos/img10.jpg', size: 10 },
    { path: 'photos/img2.jpg', size: 2 },
    { path: 'photos/raw/a.cr3', size: 100 },
    { path: 'deep/er/still/file.bin', size: 5 },
];

/** The tree as indented lines, folders ending in `/`. */
function outline(folder: Folder, depth = 0): string[] {
    const indent = '  '.repeat(depth);
    return [
        ...folder.folders.flatMap((child) => [`${indent}${child.name}/`, ...outline(child, depth + 1)]),
        ...folder.files.map((file) => `${indent}${file.name}`),
    ];
}

describe('file trees', () => {
    test('show folders first, then files, in natural order', () => {
        expect(outline(buildTree(files))).toEqual([
            'deep/er/still/',
            '  file.bin',
            'photos/',
            '  raw/',
            '    a.cr3',
            '  img2.jpg',
            '  img10.jpg',
            'notes.txt',
        ]);
    });

    test('add up what each folder holds', () => {
        const photos = buildTree(files).folders[1];
        expect([photos?.size, photos?.count]).toEqual([112, 3]);
        expect(photos && pathsIn(photos).sort()).toEqual(['photos/img10.jpg', 'photos/img2.jpg', 'photos/raw/a.cr3']);
    });

    test('keep a lone folder at the top', () => {
        expect(outline(buildTree([{ path: 'album/a.jpg', size: 1 }]))).toEqual(['album/', '  a.jpg']);
    });
});
