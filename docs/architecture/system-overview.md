# Profile Tailors Hub system overview

This page describes the current repository as implemented. Product rollout decisions and detailed
provider procedures are recorded in the [Hub architecture guide](profile-tailors-rust-suite.md);
local setup is in the [README](../../README.md), and hosting checks are in the
[readiness checklist](pt-hub-readiness.md).

## Product scope

Profile Tailors Hub is a reusable Laravel for Rust SaaS starting point, not a hosted service. The
current application includes account identity and email verification (including social login),
workspaces and invitations, newsletters (publications, subscribers, consent/unsubscribe flows,
imports, campaigns, sequences, and delivery reconciliation), social publishing, workspace-owned
media (with duplicate merging and Unsplash import), short links (with collections, custom domains,
and preferences), a public waitlist endpoint, and restricted platform administration. The Astro
marketing site is a separate workspace package. Billing, subscription entitlements, and a production
hosting service are not included.

The code currently exposes both LinkedIn and Threads publishing, Resend newsletter delivery and
webhook reconciliation, and media controls. Provider credentials, approved permissions, and a
controlled account are still required for live delivery; local/testing simulators and log transports
are not production providers. Treat code availability and the selected product rollout as separate
decisions.

## C4 views

### System context

```mermaid
flowchart LR
    member["Workspace owner or member"] --> browser["Browser"]
    admin["Platform administrator"] --> browser
    visitor["Public visitor or subscriber"] --> marketing["Astro marketing site"]
    visitor -->|"Public newsletter archive, subscribe, confirm, unsubscribe"| hub["Profile Tailors Hub<br/>Laravel Rust application"]
    browser --> hub
    marketing -->|"Optional waitlist API"| hub
    visitor --> redirect["Public links redirect process"]
    hub --> postgres[("PostgreSQL")]
    hub --> runtime["Queue, cache, and session backends"]
    hub --> mail["Configured mail transport"]
    hub --> resend["Resend API<br/>(newsletter delivery & reconciliation)"]
    resend -->|"Signed delivery webhooks"| hub
    hub --> social["LinkedIn and Threads APIs"]
    redirect --> postgres
```

The Hub application is the system boundary for account, workspace, newsletter, publishing, media,
links, and platform-administration behavior. Public visitors and subscribers also reach Hub web
routes for newsletter archives, signup, double opt-in confirmation, and unsubscribe flows. The
separately served redirect process is the public short-link entry point and shares the Hub
PostgreSQL database. The static marketing site can call the Hub's waitlist endpoint when that
feature is enabled. Mail transports, Resend (newsletter delivery, reconciliation, and incoming
webhooks), and social APIs (plus optional Unsplash media search/import) are external dependencies;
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
    web --> resend["Resend API & webhooks"]
    resend -->|"POST /api/webhooks/resend"| web
    scheduler --> resend
    worker --> resend
    web --> providers["LinkedIn / Threads APIs"]
    worker --> providers
```

`pnpm dev` (via `dev:services` in `package.json`) starts six local processes: `server` (Hub web
server), `queue` (queue worker), `scheduler`, `vite` (Vite development server), `links`
(`links-redirect` on port `9891`), and `marketing` (Astro marketing site dev server). Production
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
    handlers --> newsletters["Newsletters"]
    handlers --> publishing["Publishing"]
    handlers --> media["Media"]
    handlers --> links["Links"]
    handlers --> platform["Platform operations"]
    identity --> db[("PostgreSQL")]
    workspaces --> db
    newsletters --> db
    publishing --> db
    media --> db
    links --> db
    platform --> db
    identity --> outbox["Transactional outbox"]
    workspaces --> outbox
    newsletters --> outbox
    publishing --> outbox
    outbox --> listener["Workspace activity consumer"]
    newsletters --> resend["Resend / mail adapters"]
    publishing --> providers["LinkedIn / Threads adapters"]
    scheduler["Scheduler"] --> publishing
    scheduler --> newsletters
    worker["Queue worker"] --> publishing
    worker --> newsletters
```

The Hub is a modular monolith, not a collection of independently deployed domain services.
HTTP handlers adapt framework requests and responses to domain/application operations. All modules
use the shared PostgreSQL database; the outbox records events in the same transaction as the
business mutation. Scheduled commands drive outbox dispatch, social publishing dispatch, newsletter
dispatch/reconciliation/import cleanup, workflow recovery, and expired workspace purges.

## Bounded contexts and adapters

In this section, paths starting with `src/` or `database/` are relative to `apps/hub/`.

| Context           | Owns                                                                                                                                                                                  | Implementation boundary                                                                                                                                                                                                                                                                                                                                        |
|-------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Identity          | Accounts, enrollment, email verification, password recovery, and social logins                                                                                                        | `src/identity/domain.rs` and `application.rs` hold policy/use cases; `laravel_adapter.rs` implements `EnrollmentStore` with Laravel hashing and PostgreSQL; `social_login.rs` handles OAuth sign-in. HTTP entry points are in `src/http/handlers/auth.rs` and `social_logins.rs`.                                                                              |
| Workspaces        | Membership, roles, invitations, workspace selection, archive and recovery                                                                                                             | `src/workspaces/domain.rs` holds framework-independent policy; `application.rs` defines reader/transaction traits; `laravel_adapter.rs` implements database access and emits events.                                                                                                                                                                           |
| Newsletters       | Publications, appearance, sending domains/senders, templates, segments, sequences, recommendations, subscribers/imports, consent/unsubscribe, campaigns, delivery, and reconciliation | `src/newsletters/` owns domain/application modules and ports (`ports.rs`); `src/newsletters/infrastructure/` implements Laravel mail, `WorkspaceResendTransport`, Resend API/reconciliation, operations health, and Svix-signed webhook decoding. HTTP entry points are in `src/http/handlers/newsletter*.rs` and `src/routes/api.rs`.                         |
| Publishing        | Posts, batch creation, schedules, state transitions, accounts, shares, transfers, connections, and delivery attempts                                                                  | `src/publishing/application.rs` owns transactions and author checks; `infrastructure.rs` selects OAuth/provider delivery; `worker.rs` claims due work and records results.                                                                                                                                                                                     |
| Media             | Workspace-scoped image bytes, per-author file references, duplicate detection/merging, and Unsplash imports                                                                           | `src/media/` validates, deduplicates, merges, stores, and serves media using PostgreSQL; publishing author checks enforce workspace membership.                                                                                                                                                                                                                |
| Links             | Workspace-scoped short-link management, collections, custom domains, preferences, and redirect lookup                                                                                 | `crates/links-core` owns link domain rules (`domain.rs`), management and resolution use cases (`application.rs`), and `PostgresLinkStore` (`infrastructure.rs`). `apps/hub/src/links/` re-exports `links-core` alongside overview queries, analytics, collections, custom domains, and preferences; `apps/links-redirect/` calls `crates/links-core` directly. |
| Platform          | Public waitlist intake, administrator authorization, operational metrics, and audit records                                                                                           | `src/platform/` contains SQL-backed use cases; `src/http/handlers/platform.rs` adapts API and Inertia requests; `src/http/handlers/operations.rs` serves internal Prometheus metrics.                                                                                                                                                                          |
| Outbox / activity | Versioned durable events and workspace activity projection                                                                                                                            | `src/outbox/` owns enqueue/dispatch mechanics; `src/listeners/workspace_activity.rs` is the current projection handler.                                                                                                                                                                                                                                        |

Port/adaptor separation is strongest in Identity, Workspaces, Links (`crates/links-core`), and
Newsletters (`src/newsletters/ports.rs`). Other contexts currently use Laravel/PostgreSQL directly
rather than a generalized persistence port; do not assume every module has identical layering.
Provider and service configuration (LinkedIn, Threads, Resend, Metrics, Unsplash, Links) is in
`src/config/services.rs`, and publishing runtime selection is in `src/publishing/infrastructure.rs`.

## Data contracts

Migrations are the schema contract. The principal ownership and lifecycle relationships are:

| Data                                           | Ownership and constraints                                                                                                                                                                                                                                                                                                           | Schema source                                                                                                                                                                                                                                                                                         |
|------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Accounts, workspaces, memberships, invitations | A workspace membership ties a user to a role; invitations are email-bound and single-use. Workspace deletion cascades dependent records.                                                                                                                                                                                            | `database/migrations/0001_01_01_000000_create_users_table.rs`, `2026_12_16_181000_create_workspaces.rs`                                                                                                                                                                                               |
| Newsletters                                    | Publications, appearance, Resend accounts/domains/senders, templates, segments, sequences, recommendations, subscribers, consent/confirmations, global suppressions, imports, campaigns, deliveries, provider events, and reconciliation cursors are workspace-scoped with tenant keys and idempotent delivery/webhook correlation. | `database/migrations/2026_12_18_020000_newsletters.rs` through `2026_12_31_010000_newsletter_subscriber_imports.rs` (32 newsletter migrations)                                                                                                                                                        |
| Publishing                                     | Posts, schedules, accounts, shares, transfers, and connections belong to a user/workspace membership; `publications` is the durable state ledger and attempts are recorded separately.                                                                                                                                              | `database/migrations/2026_12_17_000000_create_publishing.rs`, `2026_12_17_010000_media_and_channels.rs`, `2026_12_19_000000_social_posting_schedules.rs`, `2026_12_22_000000_publishing_delivery_targets.rs` through `2026_12_31_000000_social_post_read_model.rs`, `2027_01_01_000000_post_media.rs` |
| Media                                          | Original image bytes are deduplicated by workspace/content digest; each user's file reference is independent and references govern blob lifetime.                                                                                                                                                                                   | `database/migrations/2026_12_17_010000_media_and_channels.rs`                                                                                                                                                                                                                                         |
| Short links                                    | Slugs are unique per host/default domain; links, collections, custom domains, and preferences belong to a workspace, use optimistic revisions, and track aggregate clicks.                                                                                                                                                          | `database/migrations/2026_12_18_000000_create_short_links.rs`, `2026_12_19_080000_link_domains.rs`, `2026_12_19_090000_link_collections_preferences.rs`                                                                                                                                               |
| Outbox and activity                            | Outbox rows contain versioned kind, stream ID, JSON payload, attempts, and dispatch/failure timestamps; activity uses event IDs for idempotency.                                                                                                                                                                                    | `database/migrations/2026_12_16_180000_create_outbox_events.rs`, `2026_12_16_182000_create_workspace_activity.rs`                                                                                                                                                                                     |
| Platform                                       | Administrator grants are separate from workspace roles; waitlist consent and audit actions are persisted.                                                                                                                                                                                                                           | `database/migrations/2026_12_18_010000_platform_admin.rs`, `2026_12_20_010000_waitlist_marketing_request.rs`                                                                                                                                                                                          |

Use the migrations and owning module as the precise source for fields, checks, and deletion rules.
Workspace IDs in sessions are navigation state only; every product operation must authorize current
membership against the requested workspace.

## HTTP and event contracts

The complete route registration is in `src/routes/web.rs` and `src/routes/api.rs`. Most
authenticated product routes return Inertia pages or session-authenticated JSON and require a
verified account.

| Contract                                                                                                                                                     | Behavior                                                                                                                                                                                                                                                                                                                           |
|--------------------------------------------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `GET /auth/{provider}/redirect` and `GET /auth/{provider}/callback`                                                                                          | Guest-only, throttled social login OAuth redirect and callback routes (`RedirectIfAuthenticated` middleware).                                                                                                                                                                                                                      |
| `GET /newsletters/publications/{id}`, `/newsletters/subscribe/{workspace}`, `/newsletters/confirm/{token}`, and `/newsletters/unsubscribe/{token}`           | Public newsletter archive, throttled signup, double opt-in confirmation, and unsubscribe flows. `POST /newsletters/unsubscribe/{token}` supports sessionless RFC 8058 one-click mail-client requests authorized by the sealed token without CSRF middleware.                                                                       |
| `/w/{workspace}/newsletters...`                                                                                                                              | Authenticated workspace newsletter management: publications, appearance, Resend provider accounts, custom domains (verify/refresh/delete), senders, templates, recommendations, segments, sequences/statuses, subscribers/suppression, subscriber imports (preview/commit/errors), and campaigns (create/show/review/update/send). |
| `POST /api/webhooks/resend`                                                                                                                                  | Svix-signed Resend delivery webhook (`64 KiB` body limit); verifies signature and timestamp and records accepted, delivered, bounced, and complained outcomes. Returns `503` if unconfigured and `401`/`400` on invalid signatures or payloads.                                                                                    |
| `GET /api/internal/metrics`                                                                                                                                  | Bearer-token-authenticated Prometheus text metrics endpoint exposing newsletter delivery health counts and dispatch monitor timestamps (`404` when `METRICS_BEARER_TOKEN` is unset/short, `401` on invalid bearer token).                                                                                                          |
| `GET /w/{workspace}/publishing`, `/posts`, `/posts/batch`, `/schedule`, `/connect`, `/disconnect`, `/accounts...`, `/account-shares...`, and `/transfers...` | Workspace-scoped publishing reads, post/batch mutations (`request_key` and optimistic revision; stale writes return `409`), posting schedules, OAuth provider connections (`GET /oauth/{provider}/callback`), account settings/deletion, share requests, and ownership transfers (with `/undo`).                                   |
| `GET`/`POST /w/{workspace}/media...` and `GET`/`POST /w/{workspace}/unsplash-photos`                                                                         | Uploads, reads, removes, lists duplicates (`/media/{file}/duplicates`), and merges (`/media/{file}/merge`) workspace/author-scoped images; throttled Unsplash search and import; `GET /delivery/images/{grant}` serves short-lived bearer grants for delivery.                                                                     |
| `/workspaces...`                                                                                                                                             | Session-authenticated workspace listing, selection, invitations, membership actions, archive, recovery, and deletion; authorization is rechecked by the workspace adapter.                                                                                                                                                         |
| `/w/{workspace}/links...`                                                                                                                                    | Session-authenticated link management (optimistic revision on updates), collections (`/collections...`), custom domains (`/domains...` including verify/delete), and preferences (`/preferences`). Public clicks are handled by the redirect process.                                                                              |
| `POST /api/waitlists/profile-tailors-launch/entries`                                                                                                         | Public JSON intake requires `consent.earlyAccess=true`; locale is `en` or `es`. Duplicate normalized emails are accepted without overwriting existing consent.                                                                                                                                                                     |
| `GET /api/version`                                                                                                                                           | Returns the Laravel for Rust version as `{ "laravel": "..." }`.                                                                                                                                                                                                                                                                    |
| `GET /{slug}` on the redirect process                                                                                                                        | Resolves default or custom host links via `links-core`, atomically increments aggregate clicks, and returns `302` (`cache-control: no-store`) for an active, unexpired link in an active workspace; otherwise returns `404`.                                                                                                       |

The transactional outbox uses stable, versioned kinds. Its event ID is scoped to the application's
database; consumers must be idempotent and must not perform remote I/O inside the consumer
transaction.

| Event kind                       | Payload and stream                                               | Current handling                                                                                                                                                                                                                      |
|----------------------------------|------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `identity.account_registered.v1` | `account_id`, `personal_workspace_id`; stream is the account ID. | `workspace_activity::apply` records `account_registered` activity for the personal workspace.                                                                                                                                         |
| `workspaces.changed.v1`          | `workspace_id`, `action`; stream is `workspace:{id}`.            | `workspace_activity::apply` projects the action when the workspace still exists. Current workspace and newsletter mutations emit this kind.                                                                                           |
| `newsletters.changed.v1`         | `workspace_id`, `action`; stream is `workspace:{id}`.            | Handled by `workspace_activity::apply` in `src/listeners/workspace_activity.rs` to project newsletter activity when the workspace exists (`newsletters:recover-outbox` also migrates pending legacy rows to `workspaces.changed.v1`). |
| `publishing.changed.v1`          | `workspace_id`, `post_id`, `action`; stream is `post:{id}`.      | Emitted on post changes and delivery outcomes, but **not handled** by the current `workspace_activity::apply` consumer. It is retried and eventually marked failed; no publishing activity projection should be assumed.              |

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
