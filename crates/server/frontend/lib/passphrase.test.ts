import { expect, test } from 'vite-plus/test';
import { generatePassphrase } from './passphrase';

test('passphrases are four groups of unambiguous characters, and differ', () => {
    const passphrases = Array.from({ length: 100 }, generatePassphrase);

    for (const passphrase of passphrases) {
        expect(passphrase).toMatch(/^[a-hj-km-np-z2-9]{4}(-[a-hj-km-np-z2-9]{4}){3}$/);
    }
    expect(new Set(passphrases).size).toBe(passphrases.length);
});
