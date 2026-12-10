import { useCallback, useEffect, useRef, useState } from 'react';
import { startTransfer, type Transfer } from '../transfer/client';
import type { Command, Report } from '../transfer/messages';

/** Runs transfers in a worker that lives as long as the component. */
export function useTransfer(onReport: (report: Report) => void): (command: Command) => void {
    const transfer = useRef<Transfer>(null);
    const listener = useRef(onReport);
    useEffect(() => {
        listener.current = onReport;
    });
    useEffect(
        () => () => {
            transfer.current?.close();
            transfer.current = null;
        },
        [],
    );

    return useCallback((command: Command) => {
        transfer.current ??= startTransfer((report) => listener.current(report));
        transfer.current.run(command);
    }, []);
}

/** Asks before closing the page while `active`. */
export function useLeaveWarning(active: boolean): void {
    useEffect(() => {
        if (!active) {
            return;
        }
        const warn = (event: BeforeUnloadEvent) => event.preventDefault();
        window.addEventListener('beforeunload', warn);

        return () => window.removeEventListener('beforeunload', warn);
    }, [active]);
}

/** Returns the URL's fragment without its `#`, which holds a share's key. */
export function useFragment(): string {
    const [fragment, setFragment] = useState(() => window.location.hash.slice(1));
    useEffect(() => {
        const update = () => setFragment(window.location.hash.slice(1));
        window.addEventListener('hashchange', update);

        return () => window.removeEventListener('hashchange', update);
    }, []);

    return fragment;
}
