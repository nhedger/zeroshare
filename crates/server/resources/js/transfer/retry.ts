const MAX_ATTEMPTS = 6;

/** A failure that may go away, such as a dropped connection or a busy server. */
export class TransientError extends Error {
    constructor(
        message: string,
        /** How long the server asked to wait, in seconds. */
        readonly retryAfter: number | null = null,
    ) {
        super(message);
    }
}

export function isTransient(status: number): boolean {
    return status >= 500 || status === 429 || status === 408;
}

export function retryAfter(value: string | null): number | null {
    const seconds = Number(value ?? NaN);

    return Number.isFinite(seconds) ? Math.min(Math.max(seconds, 0), 60) : null;
}

/** Counts attempts and waits between them, giving up after several in a row. */
export class Retries {
    private attempt = 1;

    constructor(private readonly signal: AbortSignal) {}

    /** Call this after progress, so that only consecutive failures count. */
    reset(): void {
        this.attempt = 1;
    }

    /** Waits before the next attempt, or rethrows when there shouldn't be one. */
    async wait(error: unknown): Promise<void> {
        this.signal.throwIfAborted();
        if (!(error instanceof TransientError) || this.attempt >= MAX_ATTEMPTS) {
            throw error;
        }
        await sleep((error.retryAfter ?? 0.25 * 2 ** this.attempt) * 1000, this.signal);
        this.attempt += 1;
    }
}

export async function retrying<T>(signal: AbortSignal, attempt: () => Promise<T>): Promise<T> {
    const retries = new Retries(signal);
    for (;;) {
        try {
            return await attempt();
        } catch (error) {
            await retries.wait(error);
        }
    }
}

function sleep(milliseconds: number, signal: AbortSignal): Promise<void> {
    return new Promise((resolve, reject) => {
        const abort = () => {
            clearTimeout(timer);
            reject(signal.reason as Error);
        };
        const timer = setTimeout(() => {
            signal.removeEventListener('abort', abort);
            resolve();
        }, milliseconds);
        signal.addEventListener('abort', abort, { once: true });
    });
}
