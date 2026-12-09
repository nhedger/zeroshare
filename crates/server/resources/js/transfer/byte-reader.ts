import { i18next } from '../i18n';
/** Cuts a stream of bytes into pieces of known sizes, such as files that were joined together. */
export class ByteReader {
    private rest: Uint8Array = new Uint8Array();

    constructor(private readonly source: AsyncIterator<Uint8Array>) {}

    /** Reads exactly the next `size` bytes. Finish with one piece before taking another. */
    async *take(size: number): AsyncGenerator<Uint8Array<ArrayBuffer>> {
        for (let left = size; left > 0;) {
            if (this.rest.length === 0) {
                const { done, value } = await this.source.next();
                if (done) {
                    throw new Error(i18next.t('errors.contentEndedEarly'));
                }
                this.rest = value;
                continue;
            }
            const piece = this.rest.subarray(0, left);
            this.rest = this.rest.subarray(piece.length);
            left -= piece.length;
            yield piece as Uint8Array<ArrayBuffer>;
        }
    }

    /** Reads to the end, and fails if there are bytes left. */
    async expectEnd(): Promise<void> {
        while (this.rest.length === 0) {
            const { done, value } = await this.source.next();
            if (done) {
                return;
            }
            this.rest = value;
        }
        throw new Error(i18next.t('errors.contentTooLong'));
    }
}
