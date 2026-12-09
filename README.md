# zeroshare

End-to-end encrypted file sharing on top of any S3-compatible bucket.

Send and receive files in a browser or with the `zeroshare` command. Links work in both. The client encrypts files and their names before uploading. Ciphertext goes straight to the bucket through presigned URLs, and the key stays in the part of the link after the `#`, which is never sent to the server.

```console
$ zeroshare send report.pdf photos/
Expires 2026-12-15T22:11:22Z. To delete it sooner, run:
  zeroshare delete 'https://share.example.com/s/SThwqg#delete.…'

https://share.example.com/s/SThwqg#YhVu…

$ zeroshare get 'https://share.example.com/s/SThwqg#YhVu…'
./report.pdf
./photos
```

To receive files instead, create a dropbox. Anyone with its link can send you files, and only you can open them:

```console
$ zeroshare dropbox create
Expires 2026-12-15T22:11:22Z. Keep this link to yourself: it opens what you receive.
  zeroshare dropbox list 'https://share.example.com/d/gMyaKj/files#9d_4…'

Give this link to the people who send you files:
https://share.example.com/d/gMyaKj#ISlC…

$ zeroshare send --to 'https://share.example.com/d/gMyaKj#ISlC…' contract.pdf
$ zeroshare dropbox get 'https://share.example.com/d/gMyaKj/files#9d_4…'
./eiCfWb/contract.pdf
```

## Layout

| Crate | What it is |
| --- | --- |
| `crates/server` | The API, built with [Laravel for Rust](https://laravel.com/rust/docs). It opens multipart uploads, signs URLs, and enforces expiry and download limits. Its `resources` folder holds the web client, built with Inertia, React, and [Flux](https://fluxui.dev). |
| `crates/cli` | The `zeroshare` command. |
| `crates/crypto` | Key derivation and encryption. Only clients use it. |
| `crates/protocol` | The API's types, tokens, part layout, and manifest, shared by the server and clients. |
| `crates/wasm` | `crates/crypto` for the web client, as WebAssembly. |
| `crates/xtask` | Builds `crates/wasm` and its JavaScript bindings. |

[docs/DESIGN.md](docs/DESIGN.md) describes the upload flow, the cryptography, and what the server can and can't learn.

## Development

You need Rust 1.99 or later, Node.js 22.18 or later, and Docker. Start PostgreSQL (port 5442) and [RustFS](https://rustfs.com), an S3-compatible store (port 9100):

```bash
docker compose up -d
```

Create the server's `.env`, then prepare the database, bucket, and web client, and run it. Server commands run from `crates/server`:

```bash
cd crates/server
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate
cargo run -- bucket:cors
npm install
npm run build
cargo run
```

Then open <http://localhost:8000>. Use `localhost`, not `127.0.0.1`: the bucket only accepts browsers from `APP_URL`. While working on the web client, `npm run dev` replaces the last two commands and reloads on changes.

From the root, in another terminal:

```bash
export ZEROSHARE_SERVER=http://localhost:8000
cargo run -p zeroshare -- send README.md
```

The server's tests use the same database server and bucket, and need the built web client:

```bash
cargo test --workspace
```

The web client has its own, run from `crates/server`:

```bash
npm run check
npm test
```

## Command-line client

| Command | |
| --- | --- |
| `zeroshare send <paths>...` | Encrypts and uploads files and folders, and prints a link. |
| `zeroshare get <link>` | Downloads and decrypts a share. It never overwrites files. |
| `zeroshare delete <link>` | Deletes a share, using the delete link that `send` printed. |
| `zeroshare dropbox create` | Creates a dropbox, and prints its link for senders and your private link. |
| `zeroshare send --to <link> <paths>...` | Sends files to a dropbox. |
| `zeroshare dropbox list <link>` | Lists what a dropbox received, using your private link. |
| `zeroshare dropbox get <link>` | Downloads what a dropbox received, into a folder per upload. |
| `zeroshare dropbox delete <link>` | Deletes a dropbox and everything in it, or one upload with `--upload <id>`. |

`send` takes `--expires 1h`, `--max-downloads 1`, and `--passphrase`. `dropbox create` takes `--expires`, `--passphrase`, and `--email <address>`, to get a note when something arrives. `get` and `dropbox get` take `--output <folder>`. Commands that take a link read it from standard input when it's `-`, which keeps it out of your shell history.

| Variable | |
| --- | --- |
| `ZEROSHARE_SERVER` | The server that `send` uploads to. |
| `ZEROSHARE_UPLOAD_TOKEN` | The server's upload token, if it needs one. |
| `ZEROSHARE_PASSPHRASE` | The passphrase, instead of a prompt. |

## Running a server

Beyond Laravel's own settings, the server reads:

| Variable | Default | |
| --- | --- | --- |
| `FILESYSTEM_DISK`, `AWS_*` | | The bucket. See `crates/server/.env.example`. |
| `ZEROSHARE_UPLOAD_TOKEN` | none | The token that senders and dropbox owners need. Dropboxes take files without it. **Without it, anyone who can reach the server can upload.** |
| `ZEROSHARE_MAX_SIZE` | 50 GiB | The largest share, in bytes. |
| `ZEROSHARE_MAX_EXPIRY` | 30 days | The longest lifetime, in seconds. |
| `MAIL_MAILER`, `RESEND_API_KEY`, `MAIL_FROM_ADDRESS` | `log` | How to email dropbox owners. The default only logs the emails. |

An upload token is 32 random bytes in unpadded URL-safe base64:

```bash
openssl rand -base64 32 | tr '+/' '-_' | tr -d '='
```

- Serve it over HTTPS. Browsers don't allow the web client's service worker, storage and clipboard without it.
- Run `npm ci` and `npm run build` in `crates/server` before deploying, and deploy `public/build` with the server.
- Run `bucket:cors` once, and again whenever `APP_URL` changes. It replaces the bucket's CORS rules with one that lets the web client use it.
- Keep the bucket private. Clients must be able to reach its endpoint, because they transfer directly to and from it.
- Run `schedule:run` every minute. It's what deletes expired shares and dropboxes.
- Add a bucket lifecycle rule that aborts incomplete multipart uploads after two days, as a safety net.

### On Laravel Cloud

Create the application with the root directory `crates/server`, then attach a Postgres database and a private bucket as the default disk. The bucket's CORS settings must expose the `ETag` header; Cloud allows the application's own domains, so `bucket:cors` isn't needed. Set `CACHE_STORE=database`, turn on the scheduler, and use these commands:

```bash
# Build
./cloud-build.sh

# Deploy
zeroshare-server migrate --force

# Start
zeroshare-server
```
