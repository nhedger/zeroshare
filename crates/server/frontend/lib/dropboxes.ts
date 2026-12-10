/** What this browser remembers of a dropbox: its links, keys included, which never leave it. */
export interface SavedDropbox {
    id: string;
    /** The owner's link, which opens what arrived. */
    ownerLink: string;
    /** The link for senders, known only to the browser that created the dropbox. */
    uploadLink?: string;
    expiresAt: string;
}

const KEY = 'zeroshare.dropboxes';

/** How many dropboxes this browser keeps, newest first. */
const LIMIT = 200;

/** The dropboxes this browser remembers that haven't expired, by ID. */
export function savedDropboxes(): Map<string, SavedDropbox> {
    return new Map(load().map((dropbox) => [dropbox.id, dropbox]));
}

/** Remembers a dropbox's links, keeping a link for senders that an earlier visit saved. */
export function rememberDropbox(dropbox: SavedDropbox): void {
    const earlier = savedDropboxes().get(dropbox.id);
    const saved = { ...dropbox, uploadLink: dropbox.uploadLink ?? earlier?.uploadLink };
    save([saved, ...load().filter(({ id }) => id !== dropbox.id)].slice(0, LIMIT));
}

export function forgetDropbox(id: string): void {
    save(load().filter((dropbox) => dropbox.id !== id));
}

function load(): SavedDropbox[] {
    let all: unknown;
    try {
        all = JSON.parse(localStorage.getItem(KEY) ?? '[]');
    } catch {
        return [];
    }
    const now = Date.now();

    return Array.isArray(all) ? (all as SavedDropbox[]).filter((dropbox) => Date.parse(dropbox.expiresAt) > now) : [];
}

function save(all: SavedDropbox[]): void {
    try {
        if (all.length === 0) {
            localStorage.removeItem(KEY);
        } else {
            localStorage.setItem(KEY, JSON.stringify(all));
        }
    } catch {
        // Private browsing without storage remembers nothing.
    }
}
