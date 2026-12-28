<div align="center">

# Profile Tailors Hub

**One workspace for social publishing, newsletters, media, and audience links.**

[![CI](https://img.shields.io/github/actions/workflow/status/dallay/profile-tailors-hub/ci.yml?branch=main&label=CI)](https://github.com/dallay/profile-tailors-hub/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/Rust-2024%20edition-orange?logo=rust)](https://www.rust-lang.org/)
[![Vue](https://img.shields.io/badge/Vue-3-42b883?logo=vuedotjs)](https://vuejs.org/)
[![License](https://img.shields.io/github/license/dallay/profile-tailors-hub)](LICENSE.md)

</div>

Profile Tailors Hub brings content and audience workflows together in a workspace-based application.
Teams can manage social posts, newsletter campaigns, shared media, and short links from one place.

> This repository contains the Hub application and its supporting services. It is not a hosted
> service; deployment infrastructure, provider accounts, and production operations are configured by
> the operator.

**Contents:** [Product](#product) · [Architecture](#architecture) · [Repository structure](#repository-structure) · [Get started](#get-started) · [Development](#development) · [Documentation](#documentation) · [Contributing](#contributing)

## Product

| Area                   | Capability                                                                                                                                                          |
|------------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Workspaces             | Verified accounts, personal and shared workspaces, member roles, and single-use invitations.                                                                        |
| Social publishing      | Draft and schedule posts for LinkedIn and Threads, with workspace-scoped media. Live delivery requires provider credentials, permissions, and a controlled account. |
| Newsletters            | Manage subscribers and campaigns, with consent, confirmation, unsubscribe, and delivery workflows.                                                                  |
| Short links            | Create workspace-owned links and review aggregate click activity. A separate redirect process serves public links.                                                  |
| Marketing and platform | A separately built Astro marketing site, optional waitlist intake, and restricted platform administration.                                                          |

Public self-service registration is closed by default. Billing, subscription entitlements, and a
managed hosting service are not included. The local and test publishing simulator is for
development—not live delivery.

## Architecture

This monorepo contains a modular Laravel application, an independent redirect binary, and a static
marketing site:

- **Application:** `apps/hub` uses Rust with [Laravel for Rust](https://laravel.com/rust).
- **Product UI:** Vue 3, TypeScript, Inertia, and Tailwind CSS.
- **Persistence:** PostgreSQL 18+, shared by the Hub and redirect process. See
  the [UUIDv7 upgrade procedure](docs/architecture/business-identifiers.md) before migrating
  existing data.
- **Background work:** Web server, queue worker, and scheduler run from the Hub application build.
- **Marketing:** `apps/marketing` is built and shipped independently.
- **Redirects:** `apps/links-redirect` provides the public short-link process.
- **Shared code:** Cargo libraries live in `crates/`; reusable web code and assets live in
  `shared/`.

The system overview documents module boundaries, data ownership, and current contracts. See
the [product architecture guide](docs/architecture/profile-tailors-rust-suite.md) for provider and
rollout decisions.

## Repository structure

This repository combines Cargo and pnpm workspaces. Applications are kept separate from reusable
Rust and web packages, while architecture, operations, and development guidance live alongside
their corresponding project resources.

| Path                                             | Purpose                                                                                                                                                               |
|--------------------------------------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `apps/hub/`                                      | Main Laravel for Rust application. Rust code is in `src/`, Vue pages are in `resources/js/`, migrations are in `database/migrations/`, and app tests are in `tests/`. |
| `apps/links-redirect/`                           | Independent Rust process for serving public short links.                                                                                                              |
| `apps/marketing/`                                | Separately built Astro marketing site.                                                                                                                                |
| `crates/`                                        | Reusable Rust packages, including short-link domain code and media deduplication.                                                                                     |
| `shared/web/`                                    | Framework-agnostic TypeScript types, utilities, and validation, currently imported by the marketing site.                                                             |
| `docs/`                                          | Product and system architecture, testing guidance, and operations documentation.                                                                                      |
| `infra/`                                         | Local Compose infrastructure, including optional mail, provider mocks, and monitoring.                                                                                |
| `e2e/`, `tests/`, and app-local test directories | Browser scenarios and package or repository-level tests.                                                                                                              |
| `scripts/`                                       | Local setup and repository helper scripts.                                                                                                                            |
| `specs/`                                         | Test plans.                                                                                                                                                           |
| `.agents/`                                       | Canonical shared agent instructions, skills, and commands.                                                                                                            |

## Get started

### Requirements

- Rust 1.99 or newer.
- Docker with Compose.
- CodeGraph CLI (`codegraph`).
- Node.js `^22.18.0`, `^24.11.0`, or `>=26.0.0`, and pnpm `12.30.1`.
- Bun matching `.bun-version` for `pnpm types:check`.

### Use the Dev Container

Open the repository in a Dev Container. On first creation it installs the workspace dependencies,
initializes the ignored root `.env` for Compose without replacing existing values, copies
`apps/hub/.env.example` when no local application environment exists, and starts PostgreSQL.
Then, inside the container, initialize and start the application:

```sh
if grep -qx 'APP_KEY=' apps/hub/.env; then pnpm hub key:generate; fi
pnpm hub migrate
pnpm hub identity:bootstrap
pnpm dev
```

The container uses the host Docker daemon for the isolated browser smoke tests, so open only trusted
checkouts. Development listeners bind to the container network for port forwarding, so other
containers attached to that Compose network can reach them directly; keep the network limited to
trusted containers. The forwarded app URLs match the local setup below. Install Chromium and its
system dependencies with `pnpm exec playwright install --with-deps chromium` when running the
browser
smoke tests.

### Run locally

From the repository root:

```sh
test -f apps/hub/.env || cp apps/hub/.env.example apps/hub/.env
pnpm install --frozen-lockfile
codegraph init
sh scripts/ensure-compose-env.sh
docker compose up -d --wait db

# Generate a key only for a new local environment; keep existing keys stable.
if grep -qx 'APP_KEY=' apps/hub/.env; then pnpm hub key:generate; fi

pnpm hub migrate
pnpm hub identity:bootstrap
pnpm dev
```

The example environment keeps the debug pages off and the session payload encrypted. Set
`APP_DEBUG=true` in `apps/hub/.env` for local development. Local development needs it because the
Vite development server is only picked up while debugging is on.

The example environment also names the local marketing origin in `CORS_ALLOWED_ORIGINS`, because
the marketing site posts its waitlist form to the Hub from the browser. A deployment has to name
the real marketing origin there, and nothing else. The cache store has to be shared as well: the
redirect process counts its public throttle in `CACHE_STORE`, so an in-memory store gives every
instance its own counter. The [operator checklist](docs/architecture/pt-hub-readiness.md) covers
the deployment requirements of the security hardening, including the procedure that reissues the
unsubscribe links the one-year expiry invalidated.

PostgreSQL is the only service enabled by default in Docker Compose. Use the optional local
infrastructure stack for Mailpit, social-provider WireMock stubs, and Grafana/Loki/Prometheus
monitoring; see the [local infrastructure guide](infra/README.md).

If updating an existing checkout, copy its root `.env` to `apps/hub/.env` instead of generating
a new application key. The redirect process reuses the Hub environment during local development;
configure its database connection explicitly when deploying it separately. The application-specific
`laravel` and shadcn-vue CLIs should be run from `apps/hub`.

Open `http://localhost:9890/login`, sign in as the bootstrapped owner, and request a
verification link. The local log mailer writes the link to the queue process instead of
sending real email. Once verified, choose a workspace, create a team and share a
single-use link. The dashboard shows recent events and membership counts for the active
workspace; it does not fabricate business metrics. `pnpm dev` starts the Hub at
`http://localhost:9890`, the links redirect server at `http://localhost:9891`, the marketing
site at `http://localhost:9892`, and Vite at `http://localhost:9893`, plus the queue worker and
scheduler.

### Run the browser smoke test

The end-to-end command builds the application and runs against isolated local services rather than
your development database:

```sh
pnpm exec playwright install --with-deps chromium
pnpm test:e2e
```

The smoke test creates and removes its own PostgreSQL container and loopback services. It uses
synthetic accounts and sends no real email. GitHub Actions runs the same command.

## Development

Run the checks relevant to your changes:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
just test-rust # or make test-rust

pnpm test
pnpm types:check
pnpm check
pnpm build
pnpm --filter marketing build
```

The root `Makefile` and `Justfile` provide matching shortcuts; use `make help` or `just --list` to
see the full task list. Common workflows include:

| Command         | Purpose                                                                                                                             |
|-----------------|-------------------------------------------------------------------------------------------------------------------------------------|
| `make setup`    | Prepare local environment and dependencies, start PostgreSQL, migrate, and bootstrap the local owner.                               |
| `make dev`      | Start the Hub, queue worker, scheduler, Vite, redirect server, and marketing site. Start PostgreSQL first, or use `make dev-stack`. |
| `make check`    | Check Rust formatting, Clippy, compilation, frontend lint, and frontend types.                                                      |
| `make test`     | Run Rust workspace and frontend tests.                                                                                              |
| `make test-e2e` | Run the isolated browser smoke tests.                                                                                               |

Use a reachable, disposable PostgreSQL database for Rust tests; never point `TEST_DATABASE_URL` at
development or production data. To install the repository's Git hooks, run `pnpm hooks:install`
after installing dependencies. For workflow details, see [Contributing](CONTRIBUTING.md).

## Documentation

- [Documentation index](docs/README.md) — product, architecture, testing, and operations.
- [System overview](docs/architecture/system-overview.md) — architecture, modules, and contracts.
- [Product architecture and rollout](docs/architecture/profile-tailors-rust-suite.md) — provider
  integrations and product decisions.
- [Identity and workspaces](docs/architecture/identity-and-workspaces.md) — account, membership, and
  authorization boundaries.
- [Operator checklist](docs/architecture/pt-hub-readiness.md) — readiness checks before hosting.
- [Local infrastructure](infra/README.md) — Compose profiles, WireMock, and local monitoring.
- [Short-link slug namespace](docs/architecture/short-link-slug-namespace.md) — decision brief for
  the
  shared link name space.
- [Accessibility](ACCESSIBILITY.md) — accessibility standards and checks.

## Contributing

Issues and pull requests are welcome. Read the [contribution guide](CONTRIBUTING.md)
and [Code of Conduct](CODE_OF_CONDUCT.md) before participating. For security concerns, follow the
private reporting instructions in the [Security Policy](SECURITY.md).

## License

Distributed under the [MIT License](LICENSE.md).
