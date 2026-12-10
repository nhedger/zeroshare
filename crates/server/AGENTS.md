# zeroshare server

A Laravel for Rust API that opens multipart uploads, signs bucket URLs, and tracks shares, and the web client that uses it. It must never receive plaintext, file names, or keys. Read `../../docs/DESIGN.md` before changing the API or anything cryptographic.

## Project Layout

- `src/app.rs` — Application configuration: migrations, services, and routing.
- `src/routes/` — Route definitions and rate limits (`web.rs`, `api.rs`).
- `src/http/handlers/` — Request handlers organized by resource: `api/` (the JSON API used by the web client and CLI), `admin/`, `auth/` (signing in), `account/`, and the public pages at the top level.
- `src/services/object_store.rs` — The bucket. Uses the AWS SDK, because Laravel's disks can't presign multipart uploads.
- `src/accounts.rs` — Who sent a request (upload token, API token, or the web client's pass), and deleting accounts. `src/sign_in.rs` signs in with emailed links and codes. `src/config/accounts.rs` holds who may sign in and how; `src/oidc.rs` is the OpenID Connect driver, used for GitLab, Infomaniak and the numbered providers in `src/config/oidc.rs`.
- `src/shares.rs`, `src/dropboxes.rs` — Removing and pruning shares and dropboxes, and emailing dropbox owners (`src/mail.rs`).
- `src/notifications.rs` — Emails about downloads, and confirming the addresses that emails about shares and dropboxes go to.
- `src/models/` — Database models.
- `src/config/` — Application configuration structs.
- `src/http/middleware/` — The content security policy and Inertia.
- `src/console/` — The schedule and commands.
- `database/migrations/` — Migrations.
- `frontend/pages/`, `frontend/components/` — The web client's pages. Use [Flux](https://fluxui.dev) components (`@fluxui-dev/react`) before writing new ones. Logic that only one component or page uses lives in its file, tests beside it.
- `frontend/lib/` — Helpers that several pages or components share: the server's API, formatting, the shared page props, hooks, the browser's send history, lifetimes. Also code a page would otherwise export beside its component, such as `passphrase.ts`, since React Fast Refresh only updates files that export components alone.
- `src/locale/` — The server's languages (English, French, German, Spanish, Italian): flash messages, errors and emails. Pages in `pages` in `src/routes/web.rs` have an address in each language: none for English, `/fr/…` and so on for the others; links to them go through `localize` in `frontend/i18n`. Without one, a page sends visitors to their language: the `locale` cookie, which the footer's selector and visiting a page in a language set, else the browser's `Accept-Language`. Pages people share (`/s/…`, `/d/…`) keep one address and use that language. A dropbox keeps the language it was created in, for its owner's emails.
- `frontend/i18n/` — The web client's text, through i18next. Add every new string to `locales/en.json` (keys are type-checked) and to the other four files.
- `frontend/transfer/` — Uploads and downloads, which run in a worker. The share page's URL holds the key, so never send the fragment anywhere or load code from other origins.
  `client.ts` is the page's side: it starts `worker.ts` and relays `messages.ts`. The worker runs `send/` (reading, encrypting in helper workers, uploading), `receive/` (downloading, decrypting, saving), `dropbox.ts` and `report.ts`.
- `frontend/wasm/` — Generated from `../wasm` by `npm run wasm`. Not committed.
- `tests/` — Feature tests (`#[laravel::test]`), which need the services in `../../compose.yaml`.

## Commands

Run these from `crates/server`:

- Run tests: `cargo test` (filter by name, e.g. `cargo test pruning`)
- Run app commands: `cargo run -- <command>` (e.g. `route:list`, `migrate`)
- Build the web client: `npm run build` (the page tests need it); develop with `npm run dev`
- Check and test the web client: `npm run check` (`check:fix` to fix), `npm test`
- Lint: `cargo clippy --workspace --all-targets`
- Format: `cargo fmt --all`

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
