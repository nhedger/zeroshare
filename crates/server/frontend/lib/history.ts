/** What this browser remembers of a send: enough to recognize it, share it again and delete it. */
export interface Sent {
    id: string;
    /** The title the sender gave it, if any. */
    title?: string;
    /** The whole link, key included, which never leaves this browser. Sends to a dropbox have none. */
    link?: string;
    /** The share's address with its owner token, which deletes the files but can't open them. */
    deleteLink: string;
    /** The first few file names, to recognize the send by. */
    names: string[];
    files: number;
    size: number;
    sentAt: string;
    expiresAt: string;
    toDropbox: boolean;
}

const KEY = 'zeroshare.history';

/** How many sends this browser keeps, newest first. */
const LIMIT = 200;

/** How many file names to keep for each send. */
const NAMES = 3;

/** How long expired sends stay listed, so people can see what's gone. */
const KEEP_EXPIRED = 30 * 24 * 60 * 60 * 1000;

/** The sends this browser remembers, newest first, until a while after they expire. */
export function history(): Sent[] {
    let all: Sent[];
    try {
        all = JSON.parse(localStorage.getItem(KEY) ?? '[]') as Sent[];
    } catch {
        return [];
    }
    const now = Date.now();

    return Array.isArray(all) ? all.filter((sent) => Date.parse(sent.expiresAt) + KEEP_EXPIRED > now) : [];
}

export function remember(sent: Omit<Sent, 'names' | 'files'> & { paths: string[] }): void {
    const { paths, ...rest } = sent;
    save([{ ...rest, names: paths.slice(0, NAMES), files: paths.length }, ...history()].slice(0, LIMIT));
}

export function forget(id: string): Sent[] {
    const kept = history().filter((sent) => sent.id !== id);
    save(kept);

    return kept;
}

/** Removes everything zeroshare keeps in this browser's local storage, history included. */
export function forgetAll(): void {
    try {
        Object.keys(localStorage)
            .filter((key) => key.startsWith('zeroshare.'))
            .forEach((key) => localStorage.removeItem(key));
    } catch {
        // Without storage there's nothing to remove.
    }
}

function save(all: Sent[]): void {
    try {
        if (all.length === 0) {
            localStorage.removeItem(KEY);
        } else {
            localStorage.setItem(KEY, JSON.stringify(all));
        }
    } catch {
        // Private browsing without storage keeps no history.
    }
}
