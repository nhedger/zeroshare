import { useSyncExternalStore } from 'react';
import { currentLocale, i18next } from '../i18n';
import type { Command, Report, Request, UploadStats } from './messages';
import sealWorkerUrl from './send/seal-worker?worker&url';
import workerUrl from './worker?worker&url';

export interface Transfer {
    run(command: Command): void;
    close(): void;
}

/** Starts the worker that encrypts, decrypts, and transfers, so that the page stays responsive. */
export function startTransfer(onReport: (report: Report) => void): Transfer {
    const worker = spawnWorker(workerUrl);
    worker.postMessage({ type: 'locale', code: currentLocale() } satisfies Command);
    const left = new AbortController();
    const helpers = new Set<Worker>();
    // Helpers that seal parts for the worker, which some browsers don't let workers start themselves.
    const startSealer = (id: number, port: MessagePort) => {
        const helper = spawnWorker(sealWorkerUrl);
        helpers.add(helper);
        const stop = () => {
            helper.terminate();
            helpers.delete(helper);
        };
        const failed = () => {
            stop();
            worker.postMessage({ type: 'sealer-failed', id } satisfies Command);
        };
        // A helper only tells the page that it stopped, or that it couldn't load.
        helper.addEventListener('message', ({ data }: MessageEvent<'stopped' | 'failed'>) =>
            data === 'failed' ? failed() : stop(),
        );
        helper.addEventListener('error', failed);
        helper.postMessage({ port }, [port]);
    };
    window.addEventListener('pagehide', () => left.abort(), { once: true, signal: left.signal });
    worker.addEventListener('message', ({ data }: MessageEvent<Report | Request>) => {
        switch (data.type) {
            case 'save-stream':
                // The worker falls back to another way when it's told, or when nothing happens.
                return void saveStream(data.name, data.size, data.port, left.signal).catch(() =>
                    data.port.postMessage('cancel'),
                );
            case 'keep-alive':
                return void keepStreamAlive();
            case 'start-sealer':
                return startSealer(data.id, data.port);
            case 'upload-stats':
                return setUploadStats(data.stats);
            default:
                return onReport(data);
        }
    });
    worker.addEventListener('error', () => {
        onReport({ type: 'failed', message: i18next.t('errors.couldntStart') });
    });

    return {
        run: (command) => worker.postMessage(command),
        close: () => {
            left.abort();
            worker.terminate();
            for (const helper of helpers) {
                helper.terminate();
            }
        },
    };
}

/** Starts a module worker from a `?worker&url` import, from the page or from another worker. */
function spawnWorker(scriptUrl: string): Worker {
    if (!import.meta.env.DEV) {
        return new Worker(scriptUrl, { type: 'module' });
    }
    // Vite's development server is on another origin, which workers can only import from.
    const url = new URL(scriptUrl, import.meta.url).href;
    const script = new Blob([`import ${JSON.stringify(url)};`], { type: 'text/javascript' });

    return new Worker(URL.createObjectURL(script), { type: 'module' });
}

const SCOPE = '/downloads/';

/**
 * Has the browser download what will arrive on `port`. Rejects if it has no service workers.
 *
 * Aborting `left` interrupts the download. That has to happen when the page goes away, because
 * some browsers would keep the incomplete file.
 */
async function saveStream(name: string, size: number, port: MessagePort, left: AbortSignal): Promise<void> {
    const worker = await downloadWorker();
    left.throwIfAborted();
    const id = crypto.randomUUID();
    left.addEventListener('abort', () => worker.postMessage({ type: 'abort', id }), { once: true });
    const announced = new Promise<void>((resolve) => {
        const { port1, port2 } = new MessageChannel();
        port1.onmessage = () => {
            port1.close();
            resolve();
        };
        worker.postMessage({ type: 'announce', id, name, size, port, reply: port2 }, [port, port2]);
    });
    await announced;

    // The name isn't in the URL, so the server learns nothing if the service worker misses the request.
    const frame = document.createElement('iframe');
    frame.hidden = true;
    frame.src = SCOPE + id;
    document.querySelector(`iframe[src^="${SCOPE}"]`)?.remove();
    document.body.append(frame);
}

/** Keeps the service worker running, which browsers only do for workers that receive messages. */
async function keepStreamAlive(): Promise<void> {
    (await navigator.serviceWorker.getRegistration(SCOPE))?.active?.postMessage({ type: 'keep-alive' });
}

async function downloadWorker(): Promise<ServiceWorker> {
    const registration = await navigator.serviceWorker.register(`${SCOPE}worker.js`, {
        scope: SCOPE,
        updateViaCache: 'none',
    });
    const worker = registration.active ?? registration.waiting ?? registration.installing;
    if (!worker) {
        throw new Error('The service worker was not installed.');
    }

    return new Promise((resolve, reject) => {
        const check = () => {
            if (worker.state === 'activated') {
                resolve(worker);
            } else if (worker.state === 'redundant') {
                reject(new Error('The service worker could not start.'));
            }
        };
        worker.addEventListener('statechange', check);
        check();
    });
}

let current: UploadStats | null = null;
const listeners = new Set<() => void>();

/** Keeps the latest upload stats for nerd mode, outside the pages' own state. */
export function setUploadStats(stats: UploadStats | null): void {
    current = stats;
    for (const listener of listeners) {
        listener();
    }
}

export function useUploadStats(): UploadStats | null {
    return useSyncExternalStore(
        (listener) => {
            listeners.add(listener);
            return () => listeners.delete(listener);
        },
        () => current,
    );
}
