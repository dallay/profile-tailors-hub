# Profile Tailors Hub system overview

This page describes the current repository as implemented. Product rollout decisions and detailed
provider procedures are recorded in the [Hub architecture guide](profile-tailors-rust-suite.md);
local setup is in the [README](../../README.md), and hosting checks are in the
[readiness checklist](pt-hub-readiness.md).

## Product scope

Profile Tailors Hub is a reusable Laravel for Rust SaaS starting point, not a hosted service. The
current application includes account identity and email verification, workspaces and invitations,
social publishing, workspace-owned media, short links, a public waitlist endpoint, and restricted
platform administration. The Astro marketing site is a separate workspace package. Billing,
subscription entitlements, and a production hosting service are not included.

The code currently exposes both LinkedIn and Threads publishing plus media controls. Provider
credentials, approved permissions, and a controlled account are still required for live delivery;
the local/testing simulator is not a production provider. Treat code availability and the selected
product rollout as separate decisions.

## C4 views

### System context

```mermaid
flowchart LR
    member["Workspace owner or member"] --> browser["Browser"]
    admin["Platform administrator"] --> browser
    visitor["Public visitor"] --> marketing["Astro marketing site"]
    browser --> hub["Profile Tailors Hub<br/>Laravel Rust application"]
    marketing -->|"Optional waitlist API"| hub
    visitor --> redirect["Public links redirect process"]
    hub --> postgres[("PostgreSQL")]
    hub --> runtime["Queue, cache, and session backends"]
    hub --> mail["Configured mail transport"]
    hub --> social["LinkedIn and Threads APIs"]
    redirect --> postgres
```

The Hub application is the system boundary for account, workspace, publishing, media, links, and
platform-administration behavior. The separately served redirect process is the public short-link
entry point and shares the Hub PostgreSQL database. The static marketing site can call the Hub's
waitlist endpoint when that feature is enabled. Mail and social APIs are external dependencies;
local/testing configuration can use log or simulated transports.

### Container view

```mermaid
flowchart TB
    browser["User browser"]
    subgraph Hub["Profile Tailors Hub software"]
        web["Hub web process<br/>Rust / Laravel for Rust<br/>Inertia + Vue 3"]
        worker["Queue worker<br/>Same Rust application build"]
        scheduler["Scheduler<br/>Same Rust application build"]
        redirects["Public redirect process<br/>links-redirect crate"]
        marketing["Marketing site<br/>Astro static build"]
    end
    browser --> web
    web --> db[("PostgreSQL")]
    worker --> db
    scheduler --> db
    redirects --> db
    web --> backends["Configured session, cache, and queue backends"]
    worker --> backends
    scheduler --> backends
    marketing -->|"Optional waitlist requests"| web
    web --> mail["Mail transport"]
    web --> providers["LinkedIn / Threads APIs"]
    worker --> providers
```

`pnpm dev` runs the web server, queue worker, scheduler, and Vite development server. Production
deployments may run the web, worker, and scheduler as separate processes from the same Rust build.
The redirect executable is a distinct crate and process. PostgreSQL is shared by the Hub and
redirect process; use shared, durable backends for sessions, cache, and queues when scaling the
application. The marketing site is built separately with `pnpm --filter marketing build`.

### Hub component view

```mermaid
flowchart LR
    browser["Browser / Inertia"] --> routes["Web and API routes"]
    routes --> handlers["HTTP handlers"]
    handlers --> identity["Identity"]
    handlers --> workspaces["Workspaces"]
    handlers --> publishing["Publishing"]
    handlers --> media["Media"]
    handlers --> links["Links"]
    handlers --> platform["Platform operations"]
    identity --> db[("PostgreSQL")]
    workspaces --> db
    publishing --> db
    media --> db
    links --> db
    platform --> db
    identity --> outbox["Transactional outbox"]
    workspaces --> outbox
    publishing --> outbox
    outbox --> listener["Workspace activity consumer"]
    publishing --> providers["LinkedIn / Threads adapters"]
    scheduler["Scheduler"] --> publishing
    worker["Queue worker"] --> publishing
```

The Hub is a modular monolith, not a collection of independently deployed domain services.
HTTP handlers adapt framework requests and responses to domain/application operations. All modules
use the shared PostgreSQL database; the outbox records events in the same transaction as the
business mutation.

## Bounded contexts and adapters

In this section, paths starting with `src/` or `database/` are relative to `apps/hub/`.

| Context           | Owns                                                                      | Implementation boundary                                                                                                                                                                                                             |
|-------------------|---------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Identity          | Accounts, enrollment, verification, and password recovery                 | `src/identity/domain.rs` and `application.rs` hold policy/use cases; `laravel_adapter.rs` implements `EnrollmentStore` with Laravel hashing and PostgreSQL. HTTP entry points are in `src/http/handlers/auth.rs`.                   |
| Workspaces        | Membership, roles, invitations, workspace selection, archive and recovery | `src/workspaces/domain.rs` holds framework-independent policy; `application.rs` defines reader/transaction traits; `laravel_adapter.rs` implements database access and emits events.                                                |
| Publishing        | Posts, state transitions, connections, scheduling, and delivery attempts  | `src/publishing/application.rs` owns transactions and author checks; `infrastructure.rs` selects OAuth/provider delivery; `worker.rs` claims due work and records results.                                                          |
| Media             | Workspace-scoped image bytes and per-author file references               | `src/media/` validates, deduplicates, stores, and serves media using PostgreSQL; publishing author checks enforce workspace membership.                                                                                             |
| Links             | Workspace-scoped short-link management and redirect lookup                | `src/links/domain.rs` owns link rules; `application.rs` defines management and resolution use cases with ports; `infrastructure.rs` implements PostgreSQL access. The Hub handlers and `apps/links-redirect/` call those use cases. |
| Platform          | Public waitlist intake, administrator authorization, and audit records    | `src/platform/` contains SQL-backed use cases; `src/http/handlers/platform.rs` adapts API and Inertia requests.                                                                                                                     |
| Outbox / activity | Versioned durable events and workspace activity projection                | `src/outbox/` owns enqueue/dispatch mechanics; `src/listeners/workspace_activity.rs` is the current projection handler.                                                                                                             |

Port/adaptor separation is strongest in Identity and Workspaces. Other contexts currently use
Laravel/PostgreSQL directly rather than a generalized persistence port; do not assume every module
has identical layering. Provider configuration is in `src/config/services.rs` and runtime selection
is in `src/publishing/infrastructure.rs`.

## Data contracts

Migrations are the schema contract. The principal ownership and lifecycle relationships are:

| Data                                           | Ownership and constraints                                                                                                                         | Schema source                                                                                                     |
|------------------------------------------------|---------------------------------------------------------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------|
| Accounts, workspaces, memberships, invitations | A workspace membership ties a user to a role; invitations are email-bound and single-use. Workspace deletion cascades dependent records.          | `database/migrations/0001_01_01_000000_create_users_table.rs`, `2026_12_16_181000_create_workspaces.rs`           |
| Publishing                                     | Posts and connections belong to a user/workspace membership; `publications` is the durable state ledger and attempts are recorded separately.     | `database/migrations/2026_12_17_000000_create_publishing.rs`, `2026_12_17_010000_media_and_channels.rs`           |
| Media                                          | Original image bytes are deduplicated by workspace/content digest; each user's file reference is independent and references govern blob lifetime. | `database/migrations/2026_12_17_010000_media_and_channels.rs`                                                     |
| Short links                                    | Slugs are globally unique; links belong to a workspace, use optimistic revisions, and track aggregate clicks.                                     | `database/migrations/2026_12_18_000000_create_short_links.rs`                                                     |
| Outbox and activity                            | Outbox rows contain versioned kind, stream ID, JSON payload, attempts, and dispatch/failure timestamps; activity uses event IDs for idempotency.  | `database/migrations/2026_12_16_180000_create_outbox_events.rs`, `2026_12_16_182000_create_workspace_activity.rs` |
| Platform                                       | Administrator grants are separate from workspace roles; waitlist consent and audit actions are persisted.                                         | `database/migrations/2026_12_18_010000_platform_admin.rs`                                                         |

Use the migrations and owning module as the precise source for fields, checks, and deletion rules.
Workspace IDs in sessions are navigation state only; every product operation must authorize current
membership against the requested workspace.

## HTTP and event contracts

The complete route registration is in `src/routes/web.rs` and `src/routes/api.rs`. Most
authenticated
product routes return Inertia pages or session-authenticated JSON and require a verified account.

| Contract                                                                                                      | Behavior                                                                                                                                                                                                         |
|---------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `GET /w/{workspace}/publishing` and `POST /w/{workspace}/publishing/posts?network=linkedin\|threads`          | Reads workspace-scoped posts; mutations use `request_key` for new posts and a revision for updates. Invalid transitions are rejected and stale writes return `409`.                                              |
| `POST /w/{workspace}/publishing/connect` and `/disconnect`                                                    | Starts a provider connection or removes it. Live OAuth callbacks are `GET /oauth/{provider}/callback` and are bound to the session, account, workspace, provider, state, and expiry.                             |
| `POST /w/{workspace}/media`, `GET /w/{workspace}/media/{file}`, and `POST /w/{workspace}/media/{file}/delete` | Uploads, reads, and removes workspace/author-scoped images; uploads accept JPEG/PNG and enforce size and dimension limits. `GET /delivery/images/{grant}` uses a short-lived bearer grant for provider delivery. |
| `/workspaces...`                                                                                              | Session-authenticated workspace listing, selection, invitations, membership actions, archive, recovery, and deletion; authorization is rechecked by the workspace adapter.                                       |
| `/w/{workspace}/links...`                                                                                     | Session-authenticated link management with a workspace check and optimistic revision on updates. Public clicks are handled by the redirect process, not these console routes.                                    |
| `POST /api/waitlists/profile-tailors-launch/entries`                                                          | Public JSON intake requires `consent.earlyAccess=true`; locale is `en` or `es`. Duplicate normalized emails are accepted without overwriting existing consent.                                                   |
| `GET /api/version`                                                                                            | Returns the Laravel for Rust version as `{ "laravel": "..." }`.                                                                                                                                                  |
| `GET /{slug}` on the redirect process                                                                         | Atomically increments aggregate clicks and returns a `302` for an active, unexpired link in an active workspace; otherwise returns `404`.                                                                        |

The transactional outbox uses stable, versioned kinds. Its event ID is scoped to the application's
database; consumers must be idempotent and must not perform remote I/O inside the consumer
transaction.

| Event kind                       | Payload and stream                                               | Current handling                                                                                                                                                                                                         |
|----------------------------------|------------------------------------------------------------------|--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `identity.account_registered.v1` | `account_id`, `personal_workspace_id`; stream is the account ID. | `workspace_activity::apply` records `account_registered` activity for the personal workspace.                                                                                                                            |
| `workspaces.changed.v1`          | `workspace_id`, `action`; stream is `workspace:{id}`.            | `workspace_activity::apply` projects the action when the workspace still exists.                                                                                                                                         |
| `publishing.changed.v1`          | `workspace_id`, `post_id`, `action`; stream is `post:{id}`.      | Emitted on post changes and delivery outcomes, but **not handled** by the current `workspace_activity::apply` consumer. It is retried and eventually marked failed; no publishing activity projection should be assumed. |

`outbox:dispatch` currently invokes only `workspace_activity::apply`. Consumer failures are delayed
by 30 seconds and marked failed after ten attempts. The publishing event/consumer mismatch is a
known implementation limitation to resolve before relying on outbox-driven publishing activity.
See [Identity and workspaces](identity-and-workspaces.md) for transaction and event-safety rules.

## Development, testing, and operations

- Follow the [local setup](../../README.md#get-started) to bootstrap an operator without enabling
  public signup.
- Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and backend tests with a
  disposable PostgreSQL database. Run `pnpm test`, `pnpm types:check`, `pnpm check`, and
  `pnpm build`
  for frontend changes; `pnpm test:e2e` covers the production-built browser flow.
- CI workflows under `.github/workflows/` run Rust, frontend, browser, mutation, stress, and Compose
  checks as configured. See the [mutation guide](../testing/domain-mutations.md) and
  [stress guide](../testing/stress.md) for their exact scope and safety limits.
- Before hosting, follow
  the [operator checklist](pt-hub-readiness.md#operator-checklist-before-production).
  Production provider credentials, deployment topology, backup retention, and recovery procedures
  are the adopter's responsibility to supply and verify.
