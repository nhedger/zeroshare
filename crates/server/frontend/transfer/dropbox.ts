import { checkDropboxKey, DropboxOpener, dropboxUploadToken, NewDropbox, Opener } from '../wasm/zeroshare_wasm';
import { currentLocale } from '../i18n';
import { createDropbox, dropboxContents, showDropbox, showShare } from '../lib/api';
import type { DropboxOptions, DropboxUpload, Manifest, Report } from './messages';

export async function create(options: DropboxOptions, report: (report: Report) => void, signal: AbortSignal) {
    // The web client doesn't offer a passphrase for dropboxes; `zs dropbox --passphrase` does.
    const dropbox = new NewDropbox(undefined);
    const created = await createDropbox(
        {
            public_key: dropbox.publicKey(),
            upload_hash: dropbox.uploadHash(),
            owner_hash: dropbox.ownerHash(),
            expires_in: options.expiresIn,
            email: options.email,
            locale: currentLocale(),
            title: options.title,
        },
        options.uploadToken,
        signal,
    );

    report({
        type: 'dropbox-created',
        id: created.id,
        uploadFragment: dropbox.uploadFragment(),
        ownerFragment: dropbox.ownerFragment(),
        expiresAt: created.expires_at,
        emailPending: created.email_pending,
    });
}

/** Lists what a dropbox received, with each upload's key and decrypted file list. */
export async function open(
    id: string,
    fragment: string,
    passphrase: string | null,
    report: (report: Report) => void,
    signal: AbortSignal,
) {
    const opener = new DropboxOpener(fragment, passphrase ?? undefined);
    const ownerToken = opener.ownerToken();
    const contents = await dropboxContents(id, ownerToken, signal);

    const uploads: DropboxUpload[] = [];
    for (const upload of contents.uploads) {
        const fragment = opener.openUpload(upload.sealed_secret);
        const share = new Opener(fragment, undefined);
        const details = await showShare(upload.id, share.accessToken(), signal);
        const manifest = JSON.parse(share.openManifest(details.manifest, BigInt(details.size))) as Manifest;
        uploads.push({ id: upload.id, fragment, createdAt: upload.created_at, manifest });
    }

    report({
        type: 'dropbox-opened',
        ownerToken,
        expiresAt: contents.expires_at,
        notifies: contents.notifies,
        title: contents.title ?? null,
        uploads,
    });
}

export async function find(id: string, fragment: string, report: (report: Report) => void, signal: AbortSignal) {
    const details = await showDropbox(id, dropboxUploadToken(fragment), signal);
    checkDropboxKey(fragment, details.public_key);
    report({ type: 'dropbox-found', title: details.title ?? null });
}
