import init, { PartSealer } from '../../wasm/zeroshare_wasm';
import wasmUrl from '../../wasm/zeroshare_wasm_bg.wasm?url';
import type { ToHelper, FromHelper } from './sealers';

const ready = init({ module_or_path: new URL(wasmUrl, import.meta.url) });
let sealer: PartSealer | null = null;

// The page hands over the port that the transfer worker sends parts through.
self.addEventListener(
    'message',
    (event: MessageEvent<{ port: MessagePort }>) => {
        const { port } = event.data;
        port.addEventListener('message', ({ data }: MessageEvent<ToHelper>) => {
            if (data.type === 'stop') {
                port.close();
                self.postMessage('stopped');
                self.close();
                return;
            }
            post(port, seal(data));
        });
        port.start();
        void ready.then(
            () => post(port, { type: 'ready' }),
            () => self.postMessage('failed'),
        );
    },
    { once: true },
);

function seal(job: Extract<ToHelper, { type: 'seal' }>): FromHelper {
    try {
        sealer ??= new PartSealer(job.key, job.chunks);
        const sealed = sealer.seal(job.firstChunk, job.plaintext) as Uint8Array<ArrayBuffer>;

        return { type: 'sealed', id: job.id, sealed };
    } catch (error) {
        return { type: 'failed', id: job.id, error: error instanceof Error ? error.message : String(error) };
    }
}

function post(port: MessagePort, message: FromHelper): void {
    port.postMessage(message, message.type === 'sealed' ? [message.sealed.buffer] : []);
}
