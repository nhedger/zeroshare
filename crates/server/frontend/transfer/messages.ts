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
    /** Sends to a dropbox instead, using its upload link. */
    dropbox: { id: string; fragment: string } | null;
    /** Stored by the server as is, and shown to the people with the link. */
    title: string | null;
    /** Where to email the sender when the share is downloaded. */
    email: string | null;
}

export interface DropboxOptions {
    /** In seconds. */
    expiresIn: number;
    email: string | null;
    uploadToken: string | null;
    title: string | null;
}

/** An upload in a dropbox, which is a share of its own. */
export interface DropboxUpload {
    id: string;
    fragment: string;
    createdAt: string;
    manifest: Manifest;
}

export type AbuseCategory = 'child_sexual_abuse' | 'malware' | 'phishing' | 'copyright' | 'harassment' | 'other';

export type ClaimantRole = 'rights_holder' | 'representative';

/** A report of a share, with its full link so that admins can see what's reported. */
export interface AbuseReportDraft {
    shareId: string;
    link: string;
    fragment: string;
    passphrase: string | null;
    category: AbuseCategory;
    description: string;
    email: string | null;
    /** Required for copyright reports. */
    claim: { role: ClaimantRole; rightsHolder: string; work: string } | null;
}

/** What the page asks the worker to do. */
export type Command =
    | { type: 'send'; options: SendOptions }
    | { type: 'open'; id: string; fragment: string; passphrase: string | null }
    | { type: 'download' }
    | { type: 'create-dropbox'; options: DropboxOptions }
    | { type: 'open-dropbox'; id: string; fragment: string; passphrase: string | null }
    /** Checks a dropbox's upload link before sending, and reports its title. */
    | { type: 'find-dropbox'; id: string; fragment: string }
    | { type: 'send-abuse-report'; draft: AbuseReportDraft }
    | { type: 'cancel' }
    /** A helper that `start-sealer` asked for couldn't start. */
    | { type: 'sealer-failed'; id: number }
    /** The page's language, for the worker's messages. Sent before anything else. */
    | { type: 'locale'; code: string };

/** What the worker needs the page to do, because workers can't reach service workers or, in some browsers, start workers. */
export type Request =
    | { type: 'save-stream'; name: string; size: number; port: MessagePort }
    | { type: 'keep-alive' }
    /** Starts a worker that seals parts, which talks to the transfer worker over `port`. */
    | { type: 'start-sealer'; id: number; port: MessagePort };

/** How an upload is going inside, for nerd mode. */
export interface UploadStats {
    /** Parts on the wire, and how many the adaptive limit allows, up to `maxConnections`. */
    uploading: number;
    connections: number;
    maxConnections: number;
    /** Parts being encrypted, by how many helper workers, or in the transfer worker when none could start. */
    sealing: number;
    helpers: number;
    maxHelpers: number;
    sealingHere: boolean;
    partsDone: number;
    partsTotal: number;
    partSize: number;
    retries: number;
}

/** What the worker reports back. */
export type Report =
    | { type: 'progress'; done: number; total: number }
    /** Only for nerd mode: the page doesn't pass it on. */
    | { type: 'upload-stats'; stats: UploadStats }
    /**
     * `notifies` says a dropbox's owner gets an email that files arrived. `emailPending` says the
     * sender must confirm their address with the link the server emailed before hearing of downloads.
     */
    | {
          type: 'sent';
          id: string;
          fragment: string;
          ownerToken: string;
          expiresAt: string;
          notifies: boolean;
          emailPending: boolean;
      }
    | { type: 'passphrase-needed' }
    | {
          type: 'dropbox-created';
          id: string;
          uploadFragment: string;
          ownerFragment: string;
          expiresAt: string;
          emailPending: boolean;
      }
    | {
          type: 'dropbox-opened';
          ownerToken: string;
          expiresAt: string;
          notifies: boolean;
          title: string | null;
          uploads: DropboxUpload[];
      }
    | { type: 'dropbox-found'; title: string | null }
    | { type: 'opened'; manifest: Manifest; title: string | null; expiresAt: string; downloadsLeft: number | null }
    | { type: 'download-started' }
    /** Without a file, the browser has saved it already. */
    | { type: 'downloaded'; name: string; file: Blob | null }
    | { type: 'abuse-report-sent' }
    | { type: 'cancelled' }
    | { type: 'failed'; message: string };
