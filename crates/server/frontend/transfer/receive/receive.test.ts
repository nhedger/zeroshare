import { expect, test } from 'vite-plus/test';
import { ByteReader } from './receive';
import { Source } from '../send/send';

async function* chunks(...texts: string[]): AsyncGenerator<Uint8Array> {
    for (const text of texts) {
        yield new TextEncoder().encode(text);
    }
}

async function text(pieces: AsyncIterable<Uint8Array>): Promise<string> {
    let result = '';
    for await (const piece of pieces) {
        result += new TextDecoder().decode(piece);
    }
    return result;
}

test('pieces may span, share, or skip chunks', async () => {
    const reader = new ByteReader(chunks('abc', '', 'defg', 'h'));

    expect(await text(reader.take(2))).toBe('ab');
    expect(await text(reader.take(0))).toBe('');
    expect(await text(reader.take(4))).toBe('cdef');
    expect(await text(reader.take(2))).toBe('gh');
    await reader.expectEnd();
});

test('missing and extra bytes are errors', async () => {
    await expect(text(new ByteReader(chunks('ab')).take(3))).rejects.toThrow('ended early');
    await expect(new ByteReader(chunks('', 'a')).expectEnd()).rejects.toThrow('longer');
});

test('a source joins files, including empty ones', async () => {
    const files = ['abc', '', 'de'].map((content, index) => ({
        path: `${index}`,
        file: new File([content], `${index}`),
    }));
    const source = new Source(files);
    const decode = async (size: number) => new TextDecoder().decode(await source.read(size));

    expect(await decode(4)).toBe('abcd');
    expect(await decode(4)).toBe('e');
    expect(await decode(4)).toBe('');
});
