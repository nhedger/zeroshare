import { currentLocale, i18next } from '../i18n';
import type { Command, Report, Request } from './messages';
import { keepStreamAlive, saveStream } from './save-stream';
import { spawnWorker } from './spawn';
import { setUploadStats } from './stats';
import sealWorkerUrl from './seal-worker?worker&url';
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
