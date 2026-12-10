const MIN_UPLOADS = 2;
const MAX_UPLOADS = 16;
const FIRST_UPLOADS = 4;
/** Every part in flight is held in memory until it's uploaded. */
const MEMORY_BUDGET = 128 * 1024 * 1024;
/** Shorter windows measure noise more than throughput. */
const MIN_WINDOW_MS = 1000;
/** How much faster uploads must get to be worth more parts at once. */
const MIN_GAIN = 1.1;
/** How many windows to wait before trying more parts at once again. */
const HOLD_WINDOWS = 10;

/**
 * How many parts to upload at once: more while throughput keeps rising, back to the last good
 * number when it doesn't, and half as many when the storage struggles.
 */
export class Concurrency {
    limit: number;
    readonly max: number;
    private last: { limit: number; rate: number } | null = null;
    private windows = 0;
    private holdUntil = 0;
    private windowStart: number;
    private windowBytes = 0;
    private windowParts = 0;

    constructor(
        partSize: number,
        private readonly now: () => number = () => performance.now(),
    ) {
        this.max = Math.min(MAX_UPLOADS, Math.max(MIN_UPLOADS, Math.floor(MEMORY_BUDGET / partSize)));
        this.limit = Math.min(FIRST_UPLOADS, this.max);
        this.windowStart = now();
    }

    /** Call when a part is uploaded. */
    uploaded(bytes: number): void {
        this.windowBytes += bytes;
        this.windowParts += 1;
        const elapsed = this.now() - this.windowStart;
        // A window covers a round of parts, so that parts started before a change don't count for it.
        if (this.windowParts < this.limit || elapsed < MIN_WINDOW_MS) {
            return;
        }
        this.adjust(this.windowBytes / elapsed);
        this.startWindow();
    }

    /** Call when an upload has to be retried: the network or the storage is overwhelmed. */
    struggled(): void {
        this.limit = Math.max(MIN_UPLOADS, Math.ceil(this.limit / 2));
        this.last = null;
        this.holdUntil = this.windows + HOLD_WINDOWS;
        this.startWindow();
    }

    private adjust(rate: number): void {
        this.windows += 1;
        const last = this.last;
        if (last !== null && this.limit > last.limit && rate < last.rate * MIN_GAIN) {
            this.limit = last.limit;
            this.holdUntil = this.windows + HOLD_WINDOWS;
            return;
        }
        this.last = { limit: this.limit, rate };
        if (this.windows >= this.holdUntil) {
            this.limit = Math.min(this.max, Math.ceil(this.limit * 1.5));
        }
    }

    private startWindow(): void {
        this.windowStart = this.now();
        this.windowBytes = 0;
        this.windowParts = 0;
    }
}

/** Lets at most `limit()` tasks run at once, in the order they came, following the limit as it changes. */
export class Slots {
    private running = 0;
    private readonly waiting: (() => void)[] = [];

    constructor(private readonly limit: () => number) {}

    async run<T>(signal: AbortSignal, task: () => Promise<T>): Promise<T> {
        await this.acquire(signal);
        try {
            return await task();
        } finally {
            this.running -= 1;
            this.next();
        }
    }

    private acquire(signal: AbortSignal): Promise<void> {
        signal.throwIfAborted();
        if (this.running < this.limit()) {
            this.running += 1;
            return Promise.resolve();
        }

        return new Promise((resolve, reject) => {
            const start = () => {
                signal.removeEventListener('abort', abort);
                resolve();
            };
            const abort = () => {
                this.waiting.splice(this.waiting.indexOf(start), 1);
                reject(signal.reason);
            };
            signal.addEventListener('abort', abort, { once: true });
            this.waiting.push(start);
        });
    }

    private next(): void {
        while (this.waiting.length > 0 && this.running < this.limit()) {
            this.running += 1;
            this.waiting.shift()?.();
        }
    }
}
