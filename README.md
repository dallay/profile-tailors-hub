<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## Use this template

Start with the [adoption guide](docs/adopting-the-template.md) to create your own SaaS,
or load the [optional local demo](docs/adopting-the-template.md#2-explore-with-optional-demo-data)
to explore two accounts, workspace roles and activity without sending mail.

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building
software should be a productive, rewarding experience from day one. Laravel gives you everything you
need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- A Vue frontend with [Inertia](https://laravel.com/rust/docs/inertia) and
  [shadcn-vue](https://www.shadcn-vue.com/docs/installation/laravel).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session)
  and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making
it a breeze to get started with the framework. If you're new to Laravel for Rust, start with
the [installation guide](https://laravel.com/rust/docs/installation).

## Run the mini SaaS locally

Prerequisites: Rust 1.99+, the Node and pnpm versions in `package.json`, and Docker with Compose.

```sh
test -f .env || cp .env.example .env
pnpm install --frozen-lockfile
docker compose up -d --wait db
# Generate only when APP_KEY is empty. Do not rotate an existing key during setup.
if grep -qx 'APP_KEY=' .env; then cargo run -- key:generate; fi
cargo run -- migrate
cargo run -- identity:bootstrap
pnpm dev
```

Open `http://localhost:8000/login`, sign in as the bootstrapped owner, and request a
verification link. The local log mailer writes the link to the queue process instead of
sending real email. Once verified, choose a workspace, create a team and share a
single-use link. The dashboard shows recent events and membership counts for the active
workspace; it does not fabricate business metrics. `pnpm dev` starts the web server,
queue worker, scheduler and Vite.

Run the production-built browser smoke without using your development database:

```sh
pnpm exec playwright install chromium
pnpm test:e2e
```

The smoke creates and removes its own PostgreSQL 19 container and loopback web server.
It uses synthetic accounts to verify email, invitation redemption, workspace access and
isolation, activity, encrypted history after sign-out, and single-use password recovery.
It sends no real mail. GitHub Actions runs the same command. See the
[operator checklist](docs/architecture/mini-saas-readiness.md) before hosting it.

## Identity and workspaces

The template ships with login, email verification, password recovery, and a workspace switcher.
Public signup is off by default. To start a private deployment, migrate the database, run
`cargo run -- identity:bootstrap`, sign in, and verify your email. Owners can issue short-lived,
single-use workspace invite links from workspace settings and share them with the recipient.
In development, set `REGISTRATION_OPEN=true` to exercise public signup.

Run `cargo run -- queue:work` for verification and reset mail, and `cargo run -- schedule:work`
to dispatch domain events and apply workspace retention. Use PostgreSQL, shared cache/sessions,
a real mail transport, a canonical HTTPS `APP_URL`, and an application key in production.
See [Identity and workspaces](docs/architecture/identity-and-workspaces.md) for boundaries,
tenant rules, and the transactional outbox.

## Bootstrap project documentation

Run `pnpm docs:bootstrap` from the repository root to create the missing Markdown
guides, ADR template and index, C4 outline, product brief, contracts, development and
testing guides, and operations runbook. Existing files are never overwritten.
The generated guides are drafts, not verification of the deployed system.

- Preview without writing: `pnpm docs:bootstrap --dry-run`.
- Print the reusable prompt for a coding agent: `pnpm --silent docs:bootstrap --prompt`.
- Reuse in another repository: copy `scripts/bootstrap-docs.mjs`, then run
  `node path/to/bootstrap-docs.mjs` from that project's root. No install or API key needed.

## Git hooks

Install project dependencies, then enable the local Git hooks:

```sh
pnpm install
pnpm hooks:install
```

Pre-commit checks Rust formatting and compilation, plus staged frontend files. Pre-push runs Clippy,
Rust tests, frontend tests, and TypeScript checks. Before pushing, set `TEST_DATABASE_URL` to a
reachable, disposable PostgreSQL database. The hook passes it to `cargo test` as `DATABASE_URL` and
fails fast if it is unset, so it cannot silently use the development database. Run the frontend
tests directly with `pnpm test`; CI runs the same test suite.

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by
the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

Please review [our security policy](https://github.com/laravel/rust/security/policy) on how to
report security vulnerabilities.

## License

Laravel for Rust is open-sourced software licensed under
the [MIT license](https://opensource.org/licenses/MIT).
