const SCOPE = '/downloads/';

/**
 * Has the browser download what will arrive on `port`. Rejects if it has no service workers.
 *
 * Aborting `left` interrupts the download. That has to happen when the page goes away, because
 * some browsers would keep the incomplete file.
 */
export async function saveStream(name: string, size: number, port: MessagePort, left: AbortSignal): Promise<void> {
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
export async function keepStreamAlive(): Promise<void> {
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
