import { PartSealer } from '../../wasm/zeroshare_wasm';
import type { Request } from '../messages';

/** What the transfer worker sends a helper. The key travels with each part, so any helper can take any. */
export type ToHelper =
    | {
          type: 'seal';
          id: number;
          key: Uint8Array;
          chunks: bigint;
          firstChunk: bigint;
          plaintext: Uint8Array<ArrayBuffer>;
      }
    | { type: 'stop' };

export type FromHelper =
    | { type: 'ready' }
    | { type: 'sealed'; id: number; sealed: Uint8Array<ArrayBuffer> }
    | { type: 'failed'; id: number; error: string };

interface Job {
    id: number;
    firstChunk: bigint;
    plaintext: Uint8Array<ArrayBuffer>;
    resolve: (sealed: Uint8Array<ArrayBuffer>) => void;
    reject: (error: Error) => void;
}

interface Helper {
    port: MessagePort;
    job: Job | null;
    ready: boolean;
}

/** Most helpers to start: past this, uploads rather than encryption hold things up. */
const MAX_HELPERS = 8;
/** How long a helper may take to load before it counts as failed. */
const START_TIMEOUT_MS = 10_000;

const pools = new Set<Sealers>();
let nextHelperId = 0;

/** The page couldn't start a helper. */
export function sealerFailed(id: number): void {
    for (const pool of pools) {
        pool.failed(id);
    }
}

/**
 * Seals parts in helper workers, so that several cores encrypt at once. The page starts them,
 * because some browsers don't let workers start workers. If none can start, parts are sealed
 * here instead, as they would be without helpers.
 */
export class Sealers {
    private readonly helpers = new Map<number, Helper>();
    private readonly queue: Job[] = [];
    private readonly max: number;
    private local: PartSealer | null = null;
    private broken = false;
    private nextJobId = 0;

    constructor(
        private readonly key: Uint8Array,
        private readonly chunks: bigint,
    ) {
        // Leave a core for the page, and for reading the files.
        this.max = Math.max(1, Math.min(MAX_HELPERS, (navigator.hardwareConcurrency || 2) - 1));
        pools.add(this);
    }

    /** Seals a part whose plaintext starts at `firstChunk`. The plaintext moves to a helper. */
    seal(firstChunk: bigint, plaintext: Uint8Array<ArrayBuffer>): Promise<Uint8Array<ArrayBuffer>> {
        return new Promise((resolve, reject) => {
            this.queue.push({ id: this.nextJobId++, firstChunk, plaintext, resolve, reject });
            this.dispatch();
        });
    }

    /** How many parts can be sealed at once: one per helper, or one when they're sealed here. */
    capacity(): number {
        return this.broken ? Math.max(1, this.helpers.size) : this.max;
    }

    /** Helpers ready to seal, the most there may be, and whether parts are sealed here instead. */
    stats(): { helpers: number; maxHelpers: number; sealingHere: boolean } {
        const ready = [...this.helpers.values()].filter((helper) => helper.ready).length;

        return { helpers: ready, maxHelpers: this.max, sealingHere: this.broken && this.helpers.size === 0 };
    }

    close(): void {
        pools.delete(this);
        for (const helper of this.helpers.values()) {
            helper.port.postMessage({ type: 'stop' } satisfies ToHelper);
            helper.port.close();
            helper.job?.reject(new Error('cancelled'));
        }
        this.helpers.clear();
        for (const job of this.queue.splice(0)) {
            job.reject(new Error('cancelled'));
        }
        this.local?.free();
    }

    failed(id: number): void {
        const helper = this.helpers.get(id);
        if (!helper) {
            return;
        }
        this.broken = true;
        this.helpers.delete(id);
        helper.port.close();
        helper.job?.reject(new Error('a sealing worker stopped'));
        this.dispatch();
    }

    private dispatch(): void {
        while (this.queue.length > 0) {
            const idle = [...this.helpers.values()].find((helper) => helper.ready && helper.job === null);
            if (idle) {
                this.send(idle, this.queue.shift()!);
            } else if (!this.broken && this.helpers.size < this.max) {
                this.start();
                return;
            } else if (this.helpers.size === 0) {
                this.sealHere(this.queue.shift()!);
            } else {
                return;
            }
        }
    }

    private send(helper: Helper, job: Job): void {
        helper.job = job;
        const message: ToHelper = {
            type: 'seal',
            id: job.id,
            key: this.key,
            chunks: this.chunks,
            firstChunk: job.firstChunk,
            plaintext: job.plaintext,
        };
        helper.port.postMessage(message, [job.plaintext.buffer]);
    }

    private sealHere(job: Job): void {
        try {
            this.local ??= new PartSealer(this.key, this.chunks);
            job.resolve(this.local.seal(job.firstChunk, job.plaintext) as Uint8Array<ArrayBuffer>);
        } catch (error) {
            job.reject(error instanceof Error ? error : new Error(String(error)));
        }
    }

    private start(): void {
        const id = nextHelperId++;
        const channel = new MessageChannel();
        const helper: Helper = { port: channel.port1, job: null, ready: false };
        this.helpers.set(id, helper);
        helper.port.addEventListener('message', ({ data }: MessageEvent<FromHelper>) => {
            if (data.type === 'ready') {
                helper.ready = true;
            } else {
                const job = helper.job;
                helper.job = null;
                if (data.type === 'sealed') {
                    job?.resolve(data.sealed);
                } else {
                    job?.reject(new Error(data.error));
                }
            }
            this.dispatch();
        });
        helper.port.start();
        setTimeout(() => {
            if (!helper.ready) {
                this.failed(id);
            }
        }, START_TIMEOUT_MS);
        const request: Request = { type: 'start-sealer', id, port: channel.port2 };
        self.postMessage(request, { transfer: [channel.port2] });
    }
}
