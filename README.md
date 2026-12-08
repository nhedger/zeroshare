# zeroshare

End-to-end encrypted file sharing on top of any S3-compatible bucket.

The client encrypts files and their names before uploading. Ciphertext goes straight to the bucket through presigned URLs, and the key stays in the part of the link after the `#`, which is never sent to the server.

```console
$ zeroshare send report.pdf photos/
Expires 2026-12-15T22:11:22Z. To delete it sooner, run:
  zeroshare delete 'https://share.example.com/s/8b3f…#delete.…'

https://share.example.com/s/8b3f…#AQA…

$ zeroshare get 'https://share.example.com/s/8b3f…#AQA…'
./report.pdf
./photos
```

## Layout

| Crate | What it is |
| --- | --- |
| `crates/server` | The API, built with [Laravel for Rust](https://laravel.com/rust/docs). It opens multipart uploads, signs URLs, and enforces expiry and download limits. |
| `crates/cli` | The `zeroshare` command. |
| `crates/crypto` | Key derivation and encryption. Only clients use it. |
| `crates/protocol` | The API's types, tokens, and part layout, shared by the server and clients. |

[docs/DESIGN.md](docs/DESIGN.md) describes the upload flow, the cryptography, and what the server can and can't learn.

## Development

You need Rust 1.99 or later and Docker. Start PostgreSQL (port 5442) and [RustFS](https://rustfs.com), an S3-compatible store (port 9100):

```bash
docker compose up -d
```

Create the server's `.env`, then migrate and run it. Server commands run from `crates/server`:

```bash
cd crates/server
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate
cargo run
```

From the root, in another terminal:

```bash
export ZEROSHARE_SERVER=http://localhost:8000
cargo run -p zeroshare -- send README.md
```

The server's tests use the same database server and bucket:

```bash
cargo test --workspace
```

## Client

| Command | |
| --- | --- |
| `zeroshare send <paths>...` | Encrypts and uploads files and folders, and prints a link. |
| `zeroshare get <link>` | Downloads and decrypts a share. It never overwrites files. |
| `zeroshare delete <link>` | Deletes a share, using the delete link that `send` printed. |

`send` takes `--expires 1h`, `--max-downloads 1`, and `--passphrase`. `get` takes `--output <folder>`. `get` and `delete` read the link from standard input when it's `-`, which keeps it out of your shell history.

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
| `ZEROSHARE_UPLOAD_TOKEN` | none | The token that senders need. **Without it, anyone who can reach the server can upload.** |
| `ZEROSHARE_MAX_SIZE` | 10 GiB | The largest share, in bytes. |
| `ZEROSHARE_MAX_EXPIRY` | 30 days | The longest lifetime, in seconds. |

An upload token is 32 random bytes in unpadded URL-safe base64:

```bash
openssl rand -base64 32 | tr '+/' '-_' | tr -d '='
```

- Serve it over HTTPS.
- Keep the bucket private. Clients must be able to reach its endpoint, because they transfer directly to and from it.
- Run `schedule:run` every minute. It's what deletes expired shares.
- Add a bucket lifecycle rule that aborts incomplete multipart uploads after two days, as a safety net.
