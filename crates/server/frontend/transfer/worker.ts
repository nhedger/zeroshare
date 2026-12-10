import init, { needsPassphrase } from '../wasm/zeroshare_wasm';
import wasmUrl from '../wasm/zeroshare_wasm_bg.wasm?url';
import { startI18n } from '../i18n';
import type { Command, Report, Request } from './messages';
import * as abuseReport from './report';
import * as dropbox from './dropbox';
import { OpenShare } from './receive/receive';
import { sealerFailed } from './send/sealers';
import { send } from './send/send';
import { StreamCancelled } from './receive/stream-sink';

const ready = init({ module_or_path: new URL(wasmUrl, import.meta.url) });
let localeReady: Promise<void> | null = null;
let share: OpenShare | null = null;
let current = new AbortController();

self.addEventListener('message', (event: MessageEvent<Command>) => {
    if (event.data.type === 'cancel') {
        current.abort();
        return;
    }
    if (event.data.type === 'sealer-failed') {
        sealerFailed(event.data.id);
        return;
    }
    if (event.data.type === 'locale') {
        localeReady = startI18n(event.data.code);
        return;
    }
    current = new AbortController();
    const { signal } = current;
    run(event.data, signal).catch((error: unknown) => {
        report(
            signal.aborted || error instanceof StreamCancelled
                ? { type: 'cancelled' }
                : { type: 'failed', message: describe(error) },
        );
    });
});

async function run(command: Exclude<Command, { type: 'cancel' | 'locale' }>, signal: AbortSignal): Promise<void> {
    await Promise.all([ready, localeReady ?? startI18n('en')]);
    switch (command.type) {
        case 'send':
            return send(command.options, report, signal);
        case 'open':
            if (command.passphrase === null && needsPassphrase(command.fragment)) {
                report({ type: 'passphrase-needed' });
                return;
            }
            share = await OpenShare.open(command.id, command.fragment, command.passphrase, report, signal);
            return;
        case 'download':
            return share?.download(report, ask, signal);
        case 'create-dropbox':
            return dropbox.create(command.options, report, signal);
        case 'open-dropbox':
            if (command.passphrase === null && needsPassphrase(command.fragment)) {
                report({ type: 'passphrase-needed' });
                return;
            }
            return dropbox.open(command.id, command.fragment, command.passphrase, report, signal);
        case 'find-dropbox':
            return dropbox.find(command.id, command.fragment, report, signal);
        case 'send-abuse-report':
            return abuseReport.send(command.draft, report, signal);
    }
}

function report(message: Report): void {
    self.postMessage(message);
}

function ask(request: Request): void {
    self.postMessage(request, { transfer: 'port' in request ? [request.port] : [] });
}

/** Errors from the WebAssembly module are lowercase fragments, for use in other messages. */
function describe(error: unknown): string {
    const message = error instanceof Error ? error.message : String(error);

    return `${message.charAt(0).toUpperCase()}${message.slice(1)}${/[.!?]$/.test(message) ? '' : '.'}`;
}
