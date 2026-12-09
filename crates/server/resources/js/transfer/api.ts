import { isTransient, retryAfter, retrying, TransientError } from './retry';

// These mirror the types in crates/protocol.

export interface NewShare {
    manifest: string;
    size: number;
    access_hash: string;
    owner_hash: string;
    expires_in: number;
    max_downloads: number | null;
}

export interface CreatedShare {
    id: string;
    part_size: number;
    expires_at: string;
}

export interface ShareDetails {
    manifest: string;
    size: number;
    expires_at: string;
    downloads_left: number | null;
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
    return (await (await call('POST', '', uploadToken, signal, share)).json()) as CreatedShare;
}

export async function signPart(id: string, owner: string, number: number, signal: AbortSignal): Promise<string> {
    const response = await retrying(signal, () => call('POST', `/${id}/parts`, owner, signal, { numbers: [number] }));
    const part = ((await response.json()) as { number: number; url: string }[]).find((part) => part.number === number);
    if (!part) {
        throw new Error(`The server didn't sign part ${number}.`);
    }

    return part.url;
}

export async function completeShare(
    id: string,
    owner: string,
    parts: UploadedPart[],
    signal: AbortSignal,
): Promise<void> {
    await retrying(signal, () => call('POST', `/${id}/completion`, owner, signal, { parts }));
}

export async function showShare(id: string, access: string, signal: AbortSignal): Promise<ShareDetails> {
    const response = await retrying(signal, () => call('GET', `/${id}`, access, signal));

    return (await response.json()) as ShareDetails;
}

/** Uses up one of the share's downloads. This isn't retried, so that it uses up only one. */
export async function startDownload(id: string, access: string, signal: AbortSignal): Promise<string> {
    const response = await call('POST', `/${id}/downloads`, access, signal);

    return ((await response.json()) as { url: string }).url;
}

export async function deleteShare(id: string, owner: string): Promise<void> {
    const { signal } = new AbortController();
    await retrying(signal, () => call('DELETE', `/${id}`, owner, signal));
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
        response = await fetch(`/api/shares${path}`, {
            method,
            headers,
            signal,
            credentials: 'omit',
            body: body === undefined ? undefined : JSON.stringify(body),
        });
    } catch {
        signal.throwIfAborted();
        throw new TransientError("Can't reach the server. Check your connection and try again.");
    }
    if (response.ok) {
        return response;
    }
    throw await failure(response);
}

async function failure(response: Response): Promise<Error> {
    if (response.status === 404) {
        return new Error(
            'This share isn’t available. It may have expired, run out of downloads or been deleted, or the link or passphrase is wrong.',
        );
    }
    if (response.status === 401) {
        return new Error('That upload token isn’t valid for this server.');
    }
    if (isTransient(response.status)) {
        return new TransientError(
            'The server is busy or having trouble. Try again in a moment.',
            retryAfter(response.headers.get('retry-after')),
        );
    }
    const body = (await response.json().catch(() => null)) as { message?: string } | null;

    return new Error(body?.message ?? `The server answered with status ${response.status}.`);
}
