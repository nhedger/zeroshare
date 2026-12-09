import { useSyncExternalStore } from 'react';

const STORED = 'zeroshare.nerd-mode';

let on = localStorage.getItem(STORED) === 'on';
const listeners = new Set<() => void>();

// One listener for the whole page, so that N works before a transfer starts too.
window.addEventListener('keydown', (event) => {
    if (event.key.toLowerCase() !== 'n' || event.repeat || event.metaKey || event.ctrlKey || event.altKey) {
        return;
    }
    const target = event.target;
    if (target instanceof HTMLElement && (target.isContentEditable || target.closest('input, textarea, select'))) {
        return;
    }
    on = !on;
    localStorage.setItem(STORED, on ? 'on' : 'off');
    for (const listener of listeners) {
        listener();
    }
});

/** Whether nerd mode is on. N toggles it, except while typing, and it's remembered. */
export function useNerdMode(): boolean {
    return useSyncExternalStore(
        (listener) => {
            listeners.add(listener);
            return () => listeners.delete(listener);
        },
        () => on,
    );
}
