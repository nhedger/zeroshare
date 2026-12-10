/** Letters and digits that can't be mistaken for one another when read or typed: no 0/o, 1/l/i. */
const ALPHABET = 'abcdefghjkmnpqrstuvwxyz23456789';
const GROUPS = 4;
const GROUP_LENGTH = 4;

/** A random passphrase such as `k7fm-9xqh-3dpw-w8ne`, about 79 bits, easy to read out or type. */
export function generatePassphrase(): string {
    const characters: string[] = [];
    // Rejecting bytes past the last whole multiple of the alphabet keeps every character equally likely.
    const limit = 256 - (256 % ALPHABET.length);
    while (characters.length < GROUPS * GROUP_LENGTH) {
        for (const byte of crypto.getRandomValues(new Uint8Array(32))) {
            if (byte < limit && characters.length < GROUPS * GROUP_LENGTH) {
                characters.push(ALPHABET.charAt(byte % ALPHABET.length));
            }
        }
    }

    return Array.from({ length: GROUPS }, (_, group) =>
        characters.slice(group * GROUP_LENGTH, (group + 1) * GROUP_LENGTH).join(''),
    ).join('-');
}
