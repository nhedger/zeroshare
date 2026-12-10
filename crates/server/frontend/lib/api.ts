import { i18next } from '../i18n';
import { isTransient, retryAfter, retrying, TransientError } from '../transfer/retry';

// These mirror the types in crates/protocol.

export interface NewShare {
    manifest: string;
    size: number;
    access_hash: string;
    owner_hash: string;
    expires_in: number;
    max_downloads: number | null;
    dropbox?: string;
    sealed_secret?: string;
    /** Not encrypted: only a signed-in sender sees it, in their history. */
    title?: string;
    /** Where to email the sender when the share is downloaded. Confirmed first unless it's the account's own. */
    email?: string;
    /** The language for those emails. */
    locale?: string;
}

export interface NewDropbox {
    public_key: string;
    upload_hash: string;
    owner_hash: string;
    expires_in: number;
    email: string | null;
    /** The language to email the owner in. */
    locale: string;
    /** Not encrypted: only a signed-in owner sees it, in their account. */
    title: string | null;
}

export interface CreatedDropbox {
    id: string;
    expires_at: string;
    /** Whether the address must be confirmed first, with the link the server emailed it. */
    email_pending: boolean;
}

export interface DropboxDetails {
    public_key: string;
    expires_at: string;
    /** Whether the owner gets an email when files arrive. */
    notifies: boolean;
    title?: string;
}

export interface DropboxContents {
    expires_at: string;
    notifies: boolean;
    title?: string;
    uploads: { id: string; sealed_secret: string; size: number; created_at: string }[];
}

export interface CreatedShare {
    id: string;
    part_size: number;
    expires_at: string;
    /** Whether the address must be confirmed first, with the link the server emailed it. */
    email_pending: boolean;
}

export interface ShareDetails {
    manifest: string;
    size: number;
    expires_at: string;
    downloads_left: number | null;
    /** The sender's title, which isn't encrypted. */
    title?: string;
}

export interface NewReport {
    share: string;
    category: string;
    link: string;
    passphrase: string | null;
    description: string;
    email: string | null;
    claimant_role?: string;
    rights_holder?: string;
    work?: string;
    declaration?: boolean;
}

export interface UploadedPart {
    number: number;
    etag: string;
}

/** Creates a share. This isn't retried, because a lost response would leave a second share. */
export async function createShare(
    share: NewShare,
    uploadToken: string | null,
    signal: AbortSignal,
): Promise<CreatedShare> {
    return (await (await call('POST', 'shares', uploadToken, signal, share)).json()) as CreatedShare;
}

export async function signPart(id: string, owner: string, number: number, signal: AbortSignal): Promise<string> {
    const response = await retrying(signal, () =>
        call('POST', `shares/${id}/parts`, owner, signal, { numbers: [number] }),
    );
    const part = ((await response.json()) as { number: number; url: string }[]).find((part) => part.number === number);
    if (!part) {
        throw new Error(i18next.t('errors.unsignedPart', { number }));
    }

    return part.url;
}

export async function completeShare(
    id: string,
    owner: string,
    parts: UploadedPart[],
    signal: AbortSignal,
): Promise<void> {
    await retrying(signal, () => call('POST', `shares/${id}/completion`, owner, signal, { parts }));
}

export async function showShare(id: string, access: string, signal: AbortSignal): Promise<ShareDetails> {
    const response = await retrying(signal, () => call('GET', `shares/${id}`, access, signal));

    return (await response.json()) as ShareDetails;
}

/** Uses up one of the share's downloads. This isn't retried, so that it uses up only one. */
export async function startDownload(id: string, access: string, signal: AbortSignal): Promise<string> {
    const response = await call('POST', `shares/${id}/downloads`, access, signal);

    return ((await response.json()) as { url: string }).url;
}

/** Files a report. This isn't retried, because a lost response would file it twice. */
export async function createReport(report: NewReport, signal: AbortSignal): Promise<void> {
    await call('POST', 'reports', null, signal, report);
}

export async function deleteShare(id: string, owner: string): Promise<void> {
    const { signal } = new AbortController();
    await retrying(signal, () => call('DELETE', `shares/${id}`, owner, signal));
}

/** Creates a dropbox. This isn't retried, because a lost response would leave a second one. */
export async function createDropbox(
    dropbox: NewDropbox,
    uploadToken: string | null,
    signal: AbortSignal,
): Promise<CreatedDropbox> {
    return (await (await call('POST', 'dropboxes', uploadToken, signal, dropbox)).json()) as CreatedDropbox;
}

export async function showDropbox(id: string, upload: string, signal: AbortSignal): Promise<DropboxDetails> {
    const response = await retrying(signal, () => call('GET', `dropboxes/${id}`, upload, signal));

    return (await response.json()) as DropboxDetails;
}

export async function dropboxContents(id: string, owner: string, signal: AbortSignal): Promise<DropboxContents> {
    const response = await retrying(signal, () => call('GET', `dropboxes/${id}/uploads`, owner, signal));

    return (await response.json()) as DropboxContents;
}

/** Deletes a dropbox with everything in it, or only one of its uploads. */
export async function deleteDropbox(id: string, owner: string, upload?: string): Promise<void> {
    const { signal } = new AbortController();
    const path = upload === undefined ? `dropboxes/${id}` : `dropboxes/${id}/uploads/${upload}`;
    await retrying(signal, () => call('DELETE', path, owner, signal));
}

async function call(
    method: string,
    path: string,
    token: string | null,
    signal: AbortSignal,
    body?: unknown,
): Promise<Response> {
    const headers = new Headers({ accept: 'application/json' });
    if (token !== null) {
        headers.set('authorization', `Bearer ${token}`);
    }
    if (body !== undefined) {
        headers.set('content-type', 'application/json');
    }

    let response: Response;
    try {
        // In development the worker runs from a `blob:` URL, which relative URLs can't be resolved against.
        response = await fetch(`${location.origin}/api/${path}`, {
            method,
            headers,
            signal,
            credentials: 'omit',
            body: body === undefined ? undefined : JSON.stringify(body),
        });
    } catch {
        signal.throwIfAborted();
        throw new TransientError(i18next.t('errors.unreachable'));
    }
    if (response.ok) {
        return response;
    }
    throw await failure(response);
}

async function failure(response: Response): Promise<Error> {
    if (response.status === 404) {
        return new Error(i18next.t('errors.linkGone'));
    }
    if (response.status === 401) {
        return new Error(i18next.t('errors.notAccepted'));
    }
    if (isTransient(response.status)) {
        return new TransientError(i18next.t('errors.serverBusy'), retryAfter(response.headers.get('retry-after')));
    }
    const body = (await response.json().catch(() => null)) as { message?: string } | null;

    return new Error(body?.message ?? i18next.t('errors.serverStatus', { status: response.status }));
}
