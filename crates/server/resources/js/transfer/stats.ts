import { useSyncExternalStore } from 'react';
import type { UploadStats } from './messages';

let current: UploadStats | null = null;
const listeners = new Set<() => void>();

/** Keeps the latest upload stats for nerd mode, outside the pages' own state. */
export function setUploadStats(stats: UploadStats | null): void {
    current = stats;
    for (const listener of listeners) {
        listener();
    }
}

export function useUploadStats(): UploadStats | null {
    return useSyncExternalStore(
        (listener) => {
            listeners.add(listener);
            return () => listeners.delete(listener);
        },
        () => current,
    );
}
