import { currentLocale, i18next } from '../i18n';
import type { Command, Report, Request } from './messages';
import { keepStreamAlive, saveStream } from './save-stream';
import workerUrl from './worker?worker&url';

export interface Transfer {
    run(command: Command): void;
    close(): void;
}

/** Starts the worker that encrypts, decrypts, and transfers, so that the page stays responsive. */
export function startTransfer(onReport: (report: Report) => void): Transfer {
    const worker = createWorker();
    worker.postMessage({ type: 'locale', code: currentLocale() } satisfies Command);
    const left = new AbortController();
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
        },
    };
}

function createWorker(): Worker {
    if (!import.meta.env.DEV) {
        return new Worker(workerUrl, { type: 'module' });
    }
    // Vite's development server is on another origin, which workers can only import from.
    const url = new URL(workerUrl, import.meta.url).href;
    const script = new Blob([`import ${JSON.stringify(url)};`], { type: 'text/javascript' });

    return new Worker(URL.createObjectURL(script), { type: 'module' });
}
