# zeroshare

End-to-end encrypted file sharing on top of any S3-compatible bucket.

Send and receive files in a browser or with the `zs` command. Links work in both. The client encrypts files and their names before uploading. Ciphertext goes straight to the bucket through presigned URLs, and the key stays in the part of the link after the `#`, which is never sent to the server.

```console
$ zs send report.pdf photos/
Expires 2026-12-15T22:11:22Z. To delete it sooner, run:
  zs delete 'https://share.example.com/s/SThwqg#delete.…'

https://share.example.com/s/SThwqg#YhVu…

$ zs get 'https://share.example.com/s/SThwqg#YhVu…'
./report.pdf
./photos
```

To receive files instead, create a dropbox. Anyone with its link can send you files, and only you can open them:

```console
$ zs dropbox create
Expires 2026-12-15T22:11:22Z. Keep this link to yourself: it opens what you receive.
  zs dropbox list 'https://share.example.com/d/gMyaKj/files#9d_4…'

Give this link to the people who send you files:
https://share.example.com/d/gMyaKj#ISlC…

$ zs send --to 'https://share.example.com/d/gMyaKj#ISlC…' contract.pdf
$ zs dropbox get 'https://share.example.com/d/gMyaKj/files#9d_4…'
./eiCfWb/contract.pdf
```

## Layout

| Crate | What it is |
| --- | --- |
| `crates/server` | The API, built with [Laravel for Rust](https://laravel.com/rust/docs). It opens multipart uploads, signs URLs, and enforces expiry and download limits. Its `resources` folder holds the web client, built with Inertia, React, and [Flux](https://fluxui.dev). |
| `crates/cli` | The `zs` command. |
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

## Languages

The web client and its emails come in English, French, German, Spanish and Italian. zeroshare follows the browser's language, and people can pick another in the footer. Dropbox notifications go out in the language the dropbox was created in.

## Command-line client

Install `zs` with the script your server serves, which downloads the latest GitHub release: `curl -fsSL https://share.example.com/install | sh` on macOS and Linux, or `irm https://share.example.com/install | iex` on Windows. Pushing a tag such as `v0.1.0` builds and publishes a release.

| Command | |
| --- | --- |
| `zs send <paths>...` | Encrypts and uploads files and folders, and prints a link. |
| `zs get <link>` | Downloads and decrypts a share. It never overwrites files. |
| `zs delete <link>` | Deletes a share, using the delete link that `send` printed. |
| `zs dropbox create` | Creates a dropbox, and prints its link for senders and your private link. |
| `zs send --to <link> <paths>...` | Sends files to a dropbox. |
| `zs dropbox list <link>` | Lists what a dropbox received, using your private link. |
| `zs dropbox get <link>` | Downloads what a dropbox received, into a folder per upload. |
| `zs dropbox delete <link>` | Deletes a dropbox and everything in it, or one upload with `--upload <id>`. |
| `zs login` | Signs in with your account in a browser, and saves the server and a token. |
| `zs logout` | Revokes the saved token and forgets it. |

`send` takes `--expires 1h`, `--max-downloads 1`, and `--passphrase`. `dropbox create` takes `--expires`, `--passphrase`, and `--email <address>`, to get a note when something arrives. `get` and `dropbox get` take `--output <folder>`. Commands that take a link read it from standard input when it's `-`, which keeps it out of your shell history.

| Variable | |
| --- | --- |
| `ZEROSHARE_SERVER` | The server that `send` and `dropbox create` use, instead of the one `zs login` saved. |
| `ZEROSHARE_TOKEN` | Instead of `zs login`, a token from your account page, or the server's upload token, if it needs one. `ZEROSHARE_UPLOAD_TOKEN` still works. |
| `ZEROSHARE_PASSPHRASE` | The passphrase, instead of a prompt. |

## Running a server

Beyond Laravel's own settings, the server reads:

| Variable | Default | |
| --- | --- | --- |
| `FILESYSTEM_DISK`, `AWS_*` | | The bucket. See `crates/server/.env.example`. |
| `ZEROSHARE_UPLOAD_TOKEN` | none | The token that senders and dropbox owners need. Dropboxes take files without it. **Without it, anyone who can reach the server can upload.** |
| `ZEROSHARE_REQUIRE_ACCOUNT` | `false` | Whether sending and creating dropboxes needs an account or the upload token. Downloading and sending to a dropbox never do. |
| `ZEROSHARE_EMAIL_LINKS` | `false` | Whether people may sign in with a link or code sent to their email address. The first sign-in creates the account. Needs mail, below. |
| `ZEROSHARE_ALLOWED_EMAILS` | anyone | The addresses and domains that may have an account, separated by commas, such as `example.com, *.example.com, someone@example.org`. `*.` matches any subdomain, but not the domain itself. |
| `ZEROSHARE_CONTACT_EMAIL` | none | Where people can write to you. The emails sent when an admin suspends or deletes an account give it. |
| `GOOGLE_ENABLED`, `GITHUB_ENABLED`, `MICROSOFT_ENABLED`, `GITLAB_ENABLED`, `INFOMANIAK_ENABLED` | `false` | Whether to offer signing in with each provider, once its `_CLIENT_ID` and `_CLIENT_SECRET` are set. |
| `GOOGLE_*`, `GITHUB_*`, `MICROSOFT_*`, `INFOMANIAK_*` | | Each provider's `_CLIENT_ID` and `_CLIENT_SECRET`. The callback URL is `/auth/{provider}/callback`. `MICROSOFT_TENANT` is `common` (any Microsoft account, the default), `organizations`, `consumers`, or one organization's tenant ID. |
| `GITLAB_URL` | `https://gitlab.com` | Your own GitLab server, if you sign in with one. |
| `GITLAB_SCOPES`, `OIDC_n_SCOPES` | | Scopes to ask the provider for besides `openid profile email`, separated by spaces or commas, such as `groups`. |
| `GITLAB_REQUIRED_CLAIM`, `OIDC_n_REQUIRED_CLAIM` | | A claim the provider's profile must have to sign in, as `claim=value,value`. A list claim must hold one of the values, so `groups=file-sharing,admins` lets in members of either group; a dotted name reads a nested claim, such as Keycloak's `realm_access.roles=zeroshare`. Checked at every sign-in. |
| `OIDC_1_*` … `OIDC_5_*` | | Up to five other OpenID Connect providers, such as Okta or Keycloak. Each needs `OIDC_n_CLIENT_ID`, `OIDC_n_CLIENT_SECRET`, `OIDC_n_AUTHORIZE_URL`, `OIDC_n_TOKEN_URL` and `OIDC_n_USERINFO_URL`, `OIDC_n_NAME` names its button, and `OIDC_n_ICON` may give it an icon as a `data:image/…;base64,…` URL. It's offered once all are set; its callback URL is `/auth/oidc-n/callback`. |
| `ZEROSHARE_BRAND_NAME` | | Your name in the header and page titles, in place of zeroshare's. Pages then say "Powered by zeroshare" at the bottom. |
| `ZEROSHARE_BRAND_LOGO`, `ZEROSHARE_BRAND_LOGO_DARK` | | Your logo in the header, as an `https://` or `data:image/` URL, and optionally another for dark mode. Pages may load images from its host. |
| `ZEROSHARE_ACCENT` | teal | The color of buttons and links, as a hex color such as `#4f46e5`. Pages use it as given on buttons in light mode, darken it for links until they're readable on white, lighten it for dark mode, and pick white or near-black text for buttons. |
| `ZEROSHARE_MAX_SIZE` | 50 GB | The largest share without an account, in bytes. |
| `ZEROSHARE_MAX_EXPIRY` | 30 days | The longest lifetime without an account, in seconds. |
| `ZEROSHARE_ACCOUNT_MAX_SIZE` | `ZEROSHARE_MAX_SIZE` | The largest share for signed-in accounts and the upload token, in bytes. |
| `ZEROSHARE_ACCOUNT_MAX_EXPIRY` | `ZEROSHARE_MAX_EXPIRY` | The longest lifetime for signed-in accounts and the upload token, in seconds. |
| `MAIL_MAILER`, `RESEND_API_KEY`, `MAIL_FROM_ADDRESS` | `log` | How to email sign-in links and dropbox owners. The default only logs the emails. |

An upload token is 32 random bytes in unpadded URL-safe base64:

```bash
openssl rand -base64 32 | tr '+/' '-_' | tr -d '='
```

- Serve it over HTTPS. Browsers don't allow the web client's service worker, storage and clipboard without it.
- Run `npm ci` and `npm run build` in `crates/server` before deploying, and deploy `public/build` with the server.
- Run `bucket:cors` once, and again whenever `APP_URL` changes. It replaces the bucket's CORS rules with one that lets the web client use it.
- Keep the bucket private. Clients must be able to reach its endpoint, because they transfer directly to and from it.
- Run `schedule:run` every minute. It's what deletes expired shares and dropboxes, about six hours after they expire, so that downloads already under way can finish.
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
