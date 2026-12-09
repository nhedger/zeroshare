import { readFileSync } from 'node:fs';
import { runInNewContext } from 'node:vm';
import { afterEach, beforeEach, expect, test, vi } from 'vite-plus/test';
import { openStreamSink, StreamCancelled } from './stream-sink';

const script = readFileSync('public/downloads/worker.js', 'utf8');

/** Runs the real service worker, with this test as the browser that saves the download. */
function connect({ silent = false } = {}) {
    const listeners: Record<string, (event: object) => void> = {};
    runInNewContext(script, {
        self: { addEventListener: (type: string, listener: (event: object) => void) => (listeners[type] = listener) },
        ArrayBuffer,
        Error,
        Map,
        Promise,
        ReadableStream,
        Response,
        String,
        Uint8Array,
        URL,
        setTimeout: () => 0,
        setInterval: (run: () => void, time: number) => setInterval(run, time),
        clearInterval: (timer: NodeJS.Timeout) => clearInterval(timer),
    });
    const { port1, port2 } = new MessageChannel();
    const send = (data: object) => listeners.message?.({ data, waitUntil: () => undefined });
    send({
        type: 'announce',
        id: 'a',
        name: 'é (1).txt',
        size: 3,
        port: port2,
        reply: { postMessage: () => undefined },
    });

    const controller = new AbortController();
    const sink = openStreamSink(port1, { signal: controller.signal, keepAlive: () => undefined, timeout: 100 });
    let response = Promise.resolve(new Response());
    if (!silent) {
        listeners.fetch?.({
            request: { url: 'http://localhost/downloads/a' },
            respondWith: (value: Promise<Response>) => (response = value),
        });
    }

    return { sink, response, leave: () => send({ type: 'abort', id: 'a' }) };
}

beforeEach(() => void vi.useFakeTimers({ toFake: ['setInterval', 'clearInterval'] }));
afterEach(() => void vi.useRealTimers());

test('hands the browser a download with its name, size and content', async () => {
    const { sink, response } = connect();
    const writing = sink.then(async (sink) => {
        await sink?.write(new Uint8Array([1, 2]));
        await sink?.write(new Uint8Array([3]));
        return sink?.finish();
    });

    const { headers } = await response;
    expect(headers.get('content-disposition')).toBe("attachment; filename*=UTF-8''%C3%A9%20%281%29.txt");
    expect(headers.get('content-length')).toBe('3');
    expect([...new Uint8Array(await (await response).arrayBuffer())]).toEqual([1, 2, 3]);
    expect(await writing).toBeNull();
});

test('gives way to another sink when the browser does not request the download', async () => {
    expect(await connect({ silent: true }).sink).toBeNull();
});

test('saves nothing when the transfer fails before it has content', async () => {
    const { sink, response } = connect();
    await (await sink)?.discard();

    expect((await response).status).toBe(204);
});

test.each(['fails', 'loses its page', 'stops hearing from its page'])('breaks off a download that %s', async (how) => {
    const { sink, response, leave } = connect();
    const open = await sink;
    const writing = open?.write(new Uint8Array([1]));
    const reader = (await response).body!.getReader();
    expect((await reader.read()).value).toEqual(new Uint8Array([1]));
    await writing;

    const rest = expect(reader.read()).rejects.toThrow('interrupted');
    if (how === 'fails') {
        await open?.discard();
    } else if (how === 'loses its page') {
        leave();
    } else {
        // Advancing without a pause delivers no messages, like a page that's gone.
        vi.advanceTimersByTime(25_000);
    }
    await rest;
});

test('stops the transfer when the download is cancelled in the browser', async () => {
    const { sink, response } = connect();
    const open = await sink;
    const writing = open?.write(new Uint8Array([1]));
    const reader = (await response).body!.getReader();
    await reader.read();
    await writing;

    await reader.cancel();
    await expect(open?.write(new Uint8Array([2])).then(() => open.finish())).rejects.toThrow(StreamCancelled);
});
