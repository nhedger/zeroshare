// Turns files that a page decrypts into ordinary downloads, which browsers write straight to disk.
//
// It only controls /downloads/, so it never sees a page, a share's key, or an API request. The
// other half is in frontend/transfer/receive/stream-sink.ts.

/**
 * How long a page's message keeps this worker running. It has to outlast the missed pings below:
 * if Firefox stops this worker first, it saves what it has as if that were the whole file.
 */
const KEEP_ALIVE = 60_000;

/** A page that's still there sends a ping every 5 seconds. */
const PING_INTERVAL = 5000;
const MAX_MISSED_PINGS = 4;

/** Downloads that a page has announced, but the browser hasn't requested yet. */
const announced = new Map();

/** How to interrupt the downloads that the browser is saving. */
const running = new Map();

self.addEventListener('message', (event) => {
    event.waitUntil(new Promise((resolve) => setTimeout(resolve, KEEP_ALIVE)));

    const { type, id, name, size, port, reply } = event.data;
    if (type === 'announce') {
        announced.set(id, { name, size, port });
        port.onmessage = ({ data }) => data === 'abort' && announced.delete(id);
        reply.postMessage('announced');
    } else if (type === 'abort') {
        announced.delete(id);
        running.get(id)?.();
    }
});

self.addEventListener('fetch', (event) => {
    const id = new URL(event.request.url).pathname.split('/').at(-1);
    const download = announced.get(id);
    if (download) {
        announced.delete(id);
        event.respondWith(respond(id, download));
    }
});

/** Answers once the page has something to save. Until then, a failure leaves no trace. */
function respond(id, { name, size, port }) {
    return new Promise((resolve) => {
        let controller;
        let pulled = () => undefined;
        let missedPings = 0;
        const stop = () => {
            clearInterval(timer);
            running.delete(id);
        };
        const body = new ReadableStream(
            {
                start(value) {
                    controller = value;
                },
                pull() {
                    port.postMessage('pull');
                    return new Promise((resolve) => (pulled = resolve));
                },
                cancel() {
                    stop();
                    port.postMessage('cancel');
                },
            },
            { highWaterMark: 0 },
        );

        const fail = () => {
            stop();
            // Has no effect once there was another answer.
            resolve(new Response(null, { status: 204 }));
            controller.error(new Error('The download was interrupted.'));
            pulled();
        };
        running.set(id, fail);
        const timer = setInterval(() => {
            missedPings += 1;
            if (missedPings > MAX_MISSED_PINGS) {
                fail();
            }
        }, PING_INTERVAL);
        port.onmessage = ({ data }) => {
            missedPings = 0;
            if (data instanceof ArrayBuffer) {
                controller.enqueue(new Uint8Array(data));
                pulled();
            } else if (data === 'start') {
                resolve(new Response(body, { headers: headers(name, size) }));
            } else if (data === 'end') {
                stop();
                controller.close();
                pulled();
            } else if (data === 'abort') {
                fail();
            } else if (data === 'ping') {
                port.postMessage('pong');
            }
        };
        // Only some browsers report that the page is gone. The others need the timer.
        port.addEventListener('close', fail);
        port.postMessage('requested');
    });
}

function headers(name, size) {
    const encoded = encodeURIComponent(name).replace(
        /['()*]/g,
        (character) => `%${character.charCodeAt(0).toString(16).toUpperCase()}`,
    );

    return {
        'content-type': 'application/octet-stream',
        'content-length': String(size),
        'content-disposition': `attachment; filename*=UTF-8''${encoded}`,
        'cache-control': 'no-store',
        'content-security-policy': "default-src 'none'",
        'x-content-type-options': 'nosniff',
    };
}
