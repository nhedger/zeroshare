import { i18next } from '../../i18n';
import type { Sink } from './sink';

// The service worker expects the same interval.
const PING_INTERVAL = 5000;
const MAX_MISSED_PINGS = 8;

type Message = 'requested' | 'pull' | 'pong' | 'cancel';

/**
 * Opens a sink that the browser saves from as it's written, through the service worker in
 * public/downloads/worker.js on the other end of `port`.
 *
 * Returns `null` when the browser doesn't request the download in time, so that the caller can use
 * another sink. Nothing is saved until the first write.
 */
export async function openStreamSink(
    port: MessagePort,
    { signal, keepAlive, timeout }: { signal: AbortSignal; keepAlive: () => void; timeout: number },
): Promise<Sink | null> {
    const ended = new AbortController();
    let settle: (isRequested: boolean) => void = () => {};
    const requested = new Promise<boolean>((resolve) => (settle = resolve));
    let pulls = 0;
    let missedPings = 0;
    let wake = () => {};

    const end = (reason: unknown) => {
        ended.abort(reason);
        settle(false);
        wake();
    };
    const onAbort = () => end(signal.reason);
    signal.addEventListener('abort', onAbort, { once: true });

    port.onmessage = ({ data }: MessageEvent<Message>) => {
        missedPings = 0;
        if (data === 'requested') {
            settle(true);
        } else if (data === 'pull') {
            pulls += 1;
            wake();
        } else if (data === 'cancel') {
            end(new StreamCancelled());
        }
    };
    // Browsers stop service workers that look idle, such as while a download is paused.
    const timer = setInterval(() => {
        keepAlive();
        port.postMessage('ping');
        missedPings += 1;
        if (missedPings > MAX_MISSED_PINGS) {
            end(new Error(i18next.t('errors.browserStopped')));
        }
    }, PING_INTERVAL);

    const close = (message: 'end' | 'abort') => {
        clearInterval(timer);
        signal.removeEventListener('abort', onAbort);
        port.postMessage(message);
        // Closing right away could overtake the message in some browsers.
        setTimeout(() => port.close(), 1000);
    };

    const deadline = setTimeout(() => settle(false), timeout);
    const isRequested = await requested;
    clearTimeout(deadline);
    if (!isRequested) {
        close('abort');
        signal.throwIfAborted();
        return null;
    }

    let started = false;
    /** Waits until the browser has room for more, which keeps slow disks from filling up memory. */
    const pulled = async () => {
        if (!started) {
            started = true;
            port.postMessage('start');
        }
        while (pulls === 0 && !ended.signal.aborted) {
            await new Promise<void>((resolve) => (wake = resolve));
        }
        ended.signal.throwIfAborted();
        pulls -= 1;
    };

    return {
        async write(bytes) {
            if (bytes.length === 0) {
                return;
            }
            await pulled();
            const { buffer } = bytes.slice();
            port.postMessage(buffer, [buffer]);
        },
        async finish() {
            // Another pull means that the browser has taken the last bytes.
            await pulled();
            close('end');
            return null;
        },
        discard() {
            close('abort');
            return Promise.resolve();
        },
    };
}

/** The download was cancelled in the browser's own list of downloads. */
export class StreamCancelled extends Error {}
