# Design

The server coordinates transfers and never handles content or keys. Everything that must stay secret is encrypted by `crates/crypto` in the client, which is either the command or a browser.

## Upload

| Step | Request | What happens |
| --- | --- | --- |
| 1 | `POST /api/shares` | The client sends the encrypted manifest, the exact ciphertext size, two token hashes, and limits. The server opens a multipart upload and returns the share's ID and part size. |
| 2 | `POST /api/shares/{id}/parts` | The server returns presigned `UploadPart` URLs, valid for an hour. Each signs the part's exact length, so the bucket refuses more data than was declared. |
| 3 | `PUT` to the bucket | The client uploads four parts at a time and keeps their ETags. |
| 4 | `POST /api/shares/{id}/completion` | The server completes the multipart upload, checks the object's size, and makes the share available. |

If the upload fails or is cancelled, the client deletes the share. The server removes uploads that are still unfinished after 24 hours.

## Download

| Step | Request | What happens |
| --- | --- | --- |
| 1 | `GET /api/shares/{id}` | Returns the encrypted manifest, which the client decrypts and checks. |
| 2 | `POST /api/shares/{id}/downloads` | Returns a presigned URL for the whole content, or for a byte range of it, valid for six hours, even past the share's expiry. No download starts once a share expires or runs out, but its files are kept about six more hours so that started downloads can finish. |
| 3 | `GET` from the bucket | The client decrypts as it downloads, and resumes with a range request if the connection drops. |

**One file** is downloaded on its own by asking for the chunks that hold it. Its place comes from the decrypted manifest, and each chunk's index is part of its nonce, so a chunk only decrypts at its own place. The `Range` header is signed into the URL, so the bucket refuses any other range. A download of a range resumes by asking for a URL for the rest.

**Download limits** are counted in bytes: a limit of N downloads lets the encrypted content be downloaded N times over, whole or a range at a time, and the server refuses a range that's more than what's left. The client names each visit with a random ID, and what a visit received in the last six hours isn't counted again, so files that share a chunk, a resumed download, or everything after a few files cost nothing extra. A share is used up when nothing is left.

The command writes files to a temporary folder and moves them into place once everything has been authenticated. The web client is described below.

## Dropboxes

A dropbox receives files from anyone with its upload link, and only its owner can open them. Each upload is an ordinary share whose secret is sealed to the dropbox's public key, so it's downloaded like any other share.

| Step | Request | What happens |
| --- | --- | --- |
| 1 | `POST /api/dropboxes` | The owner's client sends the dropbox's public key, two token hashes, its lifetime, and optionally an email address. |
| 2 | `GET /api/dropboxes/{id}` | A sender's client gets the public key with the upload token, and checks it against the address in its link. |
| 3 | `POST /api/shares` | The sender uploads a share as usual, with the dropbox's ID and the sealed secret, using the upload token instead of the server's. |
| 4 | `GET /api/dropboxes/{id}/uploads` | The owner's client lists finished uploads, opens each sealed secret, and downloads each share with its access token. |

Uploads last as long as their dropbox and have no download limit. The owner can delete one upload (`DELETE /api/dropboxes/{id}/uploads/{upload}`) or the dropbox with everything in it (`DELETE /api/dropboxes/{id}`), and each sender keeps a delete link for their own upload. Expired dropboxes are deleted with their uploads about six hours after they expire.

When the owner gave an email address, finishing an upload sends a note at most once an hour, without links or details. The server keeps the address until the dropbox is deleted.

The owner's link is `/d/{id}/files#{secret}`, and the upload link is `/d/{id}#{address}`.

## IDs

A share's or dropbox's ID is its database number, encoded with [Sqids](https://sqids.org) to at least six characters. It's short, not secret: anyone can decode it and estimate how many shares the server has had. Reading a share takes its access token. The object's key in the bucket is random and unrelated to the ID.

## Web client

The pages are an Inertia app. Transfers run in a worker, which uses `crates/crypto` compiled to WebAssembly, so browsers and the command share one implementation and one format.

- **The key stays in the page.** It's in the URL's fragment, which browsers don't send, and pages set `no-referrer`.
- **Uploads** go from the worker to the bucket. Encrypted parts are plain buffers: Chromium frees blobs too slowly, and uploads beyond about 2 GB failed with them.
- **Downloads** are streamed to disk while they're decrypted. The page opens a made-up URL under `/downloads/` in a hidden frame, and a service worker (`public/downloads/worker.js`) answers it with the plaintext, so browsers treat it as an ordinary download with no copy and no storage limit. The service worker only controls `/downloads/`, and never sees a key. Several files become a ZIP.
- **Incomplete downloads** must not look complete. Each chunk is authenticated before it's passed on, but the end is only known at the end, so the service worker breaks off the download when the transfer fails, when the page goes away, or when the page stops sending pings. This matters most in Firefox, which saves what it has as if it were complete when the service worker stops. That can still happen if Firefox's tab process crashes. Firefox also keeps the `.part` file of a failed download.
- **In Safari and on iOS**, without service workers, or if the browser doesn't request the download within 8 seconds, downloads are decrypted into the browser's private storage and handed to the browser to save once everything has been authenticated. WebKit could stream them too, but while it asks whether to allow a download, it keeps requesting more and holds it all in memory. Stored downloads are kept in pieces of 1 GiB, because Chromium can't write more than 2,000 MiB to one file this way, and reports that as an impossible byte count instead of an error.
- **Decrypted copies** in private storage are deleted the next time any page of the site opens, unless another tab is still using them. Someone who never returns keeps a copy until they clear the site's data.
- **The content security policy** only allows the server's own scripts, and connections to the server and the bucket.

## Tokens

Requests carry one of two bearer tokens. The server stores only their SHA-256 hashes, and answers `404` when a token doesn't match, the same as for a share that doesn't exist.

- **Owner token:** random. It uploads, completes, and deletes. The delete link contains it.
- **Access token:** derived from the share's keys. It reads the manifest and starts downloads, so knowing a share's ID isn't enough, and a wrong passphrase doesn't use up a download.
- **Dropbox owner token:** derived from the dropbox's secret. It lists and deletes what the dropbox received.
- **Dropbox upload token:** derived from the address in the upload link. It reads the public key and uploads to the dropbox, even when the server needs an upload token from everyone else.

## Cryptography

Each share has a random 16-byte secret. At 128 bits it can't be guessed, even by someone who has the ciphertext, and a longer one would only make links longer. The encryption keys derived from it are 256 bits, as the ciphers require.

The link's fragment is 22 characters of URL-safe base64, which hold 132 bits: the secret, then 3 bits for the format's version (`1`), then 1 bit for the protection (`0` for the link alone, `1` for a passphrase too).

**Keys.** HKDF-SHA256, without a salt, over the secret. With a passphrase, the input is the secret followed by the stretched passphrase. Each `info` string gives an independent 32-byte output:

| `info` | Use |
| --- | --- |
| `zeroshare/v1/content-key` | Content encryption |
| `zeroshare/v1/manifest-key` | Manifest encryption |
| `zeroshare/v1/access-token` | The access token |

**Passphrase.** Argon2id with 64 MiB, 3 passes, and 4 lanes. The salt is HKDF over the secret alone, with `info` `zeroshare/v1/passphrase-salt`.

**Manifest.** JSON listing each file's path and size, encrypted with XChaCha20-Poly1305 under a random nonce, which is stored in front of it.

**Content.** The files, concatenated in manifest order, split into 1 MiB chunks, each encrypted with ChaCha20-Poly1305. The 12-byte nonce is three zero bytes, a byte that's `1` for the last chunk, and the chunk's index as a big-endian 64-bit integer. Altered, reordered, or missing chunks, and content that ends early, all fail to decrypt. Empty content is one empty chunk.

Nonces are deterministic, so **a chunk index must never be encrypted twice with different data**. Every share has fresh keys, and the client retries parts with the ciphertext it already has. Resuming an upload in a new process would mean reading the files again, which may have changed, so it isn't supported.

**Parts.** A part is a whole number of encrypted chunks: at least 8, and enough to stay within S3's 10,000 parts.

**Dropboxes.** A dropbox has its own 16-byte secret, encoded in the owner's link like a share's. HKDF-SHA256 over it, with the stretched passphrase appended when there is one, gives an X25519 private key (`zeroshare/v1/dropbox-private-key`) and the owner token (`zeroshare/v1/dropbox-owner-token`).

The upload link's address is the first 16 bytes of SHA-256 over `zeroshare/v1/dropbox-address` and the public key, encoded like a share's secret without a passphrase. The server can't substitute a key of its own, because senders check it against the address. The upload token is HKDF over the address, with `info` `zeroshare/v1/dropbox-upload-token`.

Each upload's share secret is sealed with a fresh X25519 key pair: HKDF-SHA256 over the shared secret, salted with the ephemeral and dropbox public keys, with `info` `zeroshare/v1/dropbox-seal-key`, gives a ChaCha20-Poly1305 key. That key is used once, so the nonce is zero. The sealed secret is the ephemeral public key, the encrypted secret, and the tag: 64 bytes. Uploads to a dropbox don't use a passphrase.

## Accounts

Accounts are optional, and only identify senders. They hold no keys: a share's link and a dropbox's private link stay with whoever made them, so the account page lists what an account sent, and can delete it, but can't open it. The sign-in pages exist only when the operator switches on email links or a provider, and only allowed addresses get an account. There are no passwords: every account's address is proven when it's created.

- **Email links:** the server emails a link and a six-digit code that work once, for 15 minutes, and keeps only their hashes. The link opens a page with a button, because mail scanners open links without anyone clicking them. The code is for opening the email on another device, and stops working after five wrong guesses. Each address gets at most five emails an hour.
- **Providers:** Google, GitHub, Microsoft, GitLab (including self-hosted), Infomaniak, or up to five other OpenID Connect providers, numbered `OIDC_1_*` to `OIDC_5_*`. Only the provider's confirmed address counts. Pages show the provider's picture when it comes from a host the content security policy allows (GitHub's or Google's), and the address's Gravatar otherwise.

The API stays stateless. Senders show who they are with a bearer token:

- **The upload token** from the operator.
- **An API token** that an account created for the command. The server stores its hash.
- **A pass** that pages give a signed-in account with an allowed address: the account's ID and an expiry 12 hours away, encrypted with the app key. The web client sends from a worker that doesn't carry cookies, so it can't use the session.

An account that's no longer allowed can't send. Uploads to a dropbox belong to nobody, because senders to a dropbox don't need an account. Deleting an account deletes everything it sent, and its dropboxes with what's in them.

## Abuse reports

The server can't see what's in a share, so a report must carry the share's full link, which the abuse form at `/abuse` asks for. The reporter's browser first checks that the link, and the passphrase if there is one, open the share (`GET /api/shares/{id}` with its access token), then sends the report (`POST /api/reports`). The server checks that the link is the reported share's and has a key, stores it with the category, the reporter's description and address, and the email address of the account that sent the share, and emails `ZEROSHARE_CONTACT_EMAIL` without the link. Copyright reports also need the claimant's role, rights holder and work, an address, and a declaration.

Reports aren't encrypted: they exist so that admins can see what was reported. To keep keys out of the database as briefly as possible, resolving a report, or deleting its share, clears the link, passphrase and what the reporter wrote.

Admins can hold a share: it can't be downloaded, and isn't deleted when it expires or when its account or dropbox is deleted, until an admin releases or deletes it. This keeps evidence for the police. They can also suspend an account without emailing its owner.

## What the server can learn

The server and bucket see each share's total size, which byte ranges recipients download (so roughly, to within a chunk, where the files they download on their own start and end), which account sent it if there was one, its timing and limits, how often it's downloaded, the size of its manifest, and clients' IP addresses. For a dropbox, they also see which uploads it received, and its owner's email address if they gave one. Senders may give a share, and owners a dropbox, a title. It isn't encrypted: the server stores it, and shows it to anyone with the link, and to the account that made it. The clients say so where the title is entered.

They can't see file contents, names, or individual sizes, or the link's secret or passphrase, unless someone reports the share with its full link, which the server keeps until the report is resolved. Someone who takes over the server or bucket can delete or withhold shares, but can't alter one without the client noticing. This assumes a client that they don't control; see the limits below for the web client.

## Limits of the design

- Whoever has the link can read the share. `--passphrase` helps when the link may leak, if the passphrase is sent another way.
- A download limit counts the bytes that URLs were issued for. A recipient can reuse their URL until it lapses, and can always keep the files. A URL for everything also accepts any range of it.
- Deleting or expiring a share doesn't reach copies that were already downloaded, or the bucket's own backups or versions.
- The web client is code that the server sends on every visit. Someone who takes over the server can change it to leak keys. The command doesn't have this weakness, so use it when the server isn't trusted.
- Unless the operator requires accounts, the sender isn't authenticated, and anyone can make a link. Anyone with a dropbox's upload link can always send to it.
- A dropbox's email address isn't verified, so someone could enter another person's. They get at most one note an hour per dropbox.
- The cryptography uses standard constructions, but hasn't been independently audited.
