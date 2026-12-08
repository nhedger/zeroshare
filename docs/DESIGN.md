# Design

The server coordinates transfers and never handles content or keys. Everything that must stay secret is encrypted by `crates/crypto` in the client.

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
| 2 | `POST /api/shares/{id}/downloads` | Uses up one download and returns a presigned URL, valid for six hours or until the share expires. |
| 3 | `GET` from the bucket | The client decrypts as it downloads, and resumes with a range request if the connection drops. |

Files are written to a temporary folder and moved into place once everything has been authenticated.

## Tokens

Requests carry one of two bearer tokens. The server stores only their SHA-256 hashes, and answers `404` when a token doesn't match, the same as for a share that doesn't exist.

- **Owner token:** random. It uploads, completes, and deletes. The delete link contains it.
- **Access token:** derived from the share's keys. It reads the manifest and starts downloads, so knowing a share's ID isn't enough, and a wrong passphrase doesn't use up a download.

## Cryptography

Each share has a random 32-byte secret. The link's fragment is the unpadded URL-safe base64 of a version byte (`1`), a protection byte (`0` for the link alone, `1` for a passphrase too), and the secret.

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

## What the server can learn

The server and bucket see each share's total size, its timing and limits, how often it's downloaded, the size of its manifest, and clients' IP addresses.

They can't see file contents, names, or individual sizes, or the link's secret or passphrase. Someone who takes over the server or bucket can delete or withhold shares, but can't alter one without the client noticing.

## Limits of the design

- Whoever has the link can read the share. `--passphrase` helps when the link may leak, if the passphrase is sent another way.
- A download limit counts the URLs that were issued. A recipient can reuse their URL until it lapses, and can always keep the files.
- Deleting or expiring a share doesn't reach copies that were already downloaded, or the bucket's own backups or versions.
- The sender isn't authenticated. Anyone can make a link.
- The cryptography uses standard constructions, but hasn't been independently audited.
