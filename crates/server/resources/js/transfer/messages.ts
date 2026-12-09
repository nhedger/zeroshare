/** A file to send, and its path in the share. */
export interface SourceFile {
    path: string;
    file: File;
}

export interface Manifest {
    files: { path: string; size: number }[];
}

export interface SendOptions {
    files: SourceFile[];
    /** In seconds. */
    expiresIn: number;
    maxDownloads: number | null;
    passphrase: string | null;
    uploadToken: string | null;
}

/** What the page asks the worker to do. */
export type Command =
    | { type: 'send'; options: SendOptions }
    | { type: 'open'; id: string; fragment: string; passphrase: string | null }
    | { type: 'download' }
    | { type: 'cancel' };

/** What the worker needs the page to do, because workers can't reach service workers. */
export type Request = { type: 'save-stream'; name: string; size: number; port: MessagePort } | { type: 'keep-alive' };

/** What the worker reports back. */
export type Report =
    | { type: 'progress'; done: number; total: number }
    | { type: 'sent'; id: string; fragment: string; ownerToken: string; expiresAt: string }
    | { type: 'passphrase-needed' }
    | { type: 'opened'; manifest: Manifest; expiresAt: string; downloadsLeft: number | null }
    | { type: 'download-started' }
    /** Without a file, the browser has saved it already. */
    | { type: 'downloaded'; name: string; file: Blob | null }
    | { type: 'cancelled' }
    | { type: 'failed'; message: string };
