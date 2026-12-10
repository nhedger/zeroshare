import { describe, expect, test } from 'vite-plus/test';
import { fileRange } from './ranges';

// Chunks of 10 bytes, each 2 bytes longer once encrypted.
const files = [
    { path: 'a', size: 4 },
    { path: 'b', size: 0 },
    { path: 'c', size: 12 },
    { path: 'd', size: 3 },
];
const encrypted = 19 + 2 * 2;
const range = (file: number) => fileRange(files, file, encrypted, 10, 12);

describe('file ranges', () => {
    test('cover the chunks that hold the file', () => {
        expect(range(0)).toEqual({ firstChunk: 0, start: 0, end: 12, skip: 0 });
        expect(fileRange([...files, { path: 'e', size: 30 }], 2, 60, 10, 12)).toEqual({
            firstChunk: 0,
            start: 0,
            end: 24,
            skip: 4,
        });
        expect(range(2)).toEqual({ firstChunk: 0, start: 0, end: encrypted, skip: 4 });
    });

    test('end with the content', () => {
        expect(range(3)).toEqual({ firstChunk: 1, start: 12, end: encrypted, skip: 6 });
    });

    test('are empty for empty files', () => {
        expect(range(1)).toBeNull();
    });
});
