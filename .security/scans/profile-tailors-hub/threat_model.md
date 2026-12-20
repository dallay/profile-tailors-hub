# Threat Model — profile-tailors-hub

Scope: this repository at commit `daf24cf` (branch `main`).
Status: repository-scoped. Not tied to a single feature or a single diff.

## 1. Repository at a glance

`profile-tailors-hub` is a multi-tenant SaaS for independent professionals ("profile
tailors") who need a personal site, a link shortener, a media library, a newsletter
audience, and a social publishing pipeline. It is a Rust monorepo built on
`laravel-rust` (a Rust port of the Laravel framework idioms), with an Inertia + Vue 3
+ TypeScript frontend.

Primary runtime surfaces:

| Surface | Entry point | Role |
| --- | --- | --- |
| Hub application (authenticated product) | `apps/hub` (`laravel-rust`, Inertia SSR-less SPA) | Multi-tenant product: workspaces, short links, media, newsletters, publishing |
| Redirect service | `apps/links-redirect` | Public 302 resolver for short links |
| Shared domain crate | `crates/links-core` | Link rules and persistence used by both |
| Media dedup crate | `crates/media-dedup` | Content addressing (blake3) and local CAS |
| Marketing site | `apps/marketing` (Astro) | Public static site, waitlist form, changelog |
| Shared web package | `shared/web` | Consent, changelog storage, Sentry payload sanitizer |
| Queue worker and scheduler | `apps/hub` console commands | Async delivery, reconciliation, outbox dispatch |

Out of scope by evidence: `apps/hub/tests`, `e2e/`, `tests/scripts`, `*.test.ts` files,
`shared/web/coverage/`, `target/`, `node_modules/`. These are developer-only and are not
part of a deployed product surface.

## 2. Assets and privileges

Sensitive data handled:

- Account credentials: password hashes (bcrypt), session payloads, email verification
  and password-reset tokens, `remember_token`.
- OAuth credentials for LinkedIn and Threads: `client_secret`, and per-user access
  tokens stored encrypted in `social_connections.credential`.
- Newsletter subscriber PII: email addresses, consent timestamps and consent source,
  global and per-workspace suppression lists.
- Tenant content: media blobs (images), campaign bodies, published post bodies,
  workspace names and membership.
- Capability tokens: encrypted media image grants (5 min), newsletter confirmation
  tokens (24 h), newsletter unsubscribe grants (no expiry), workspace invitation
  tokens (24 h, stored as a sha256 digest).
- Infrastructure secrets: `APP_KEY`, `RESEND_API_KEY`, `RESEND_WEBHOOK_SECRET`,
  `METRICS_BEARER_TOKEN`, `DATABASE_URL`.
- Tenant boundary: every row in `workspaces`, `short_links`, `media_files`,
  `media_blobs`, `newsletter_*`, `posts`, `social_connections` belongs to exactly one
  workspace.

Privileged actions:

- Platform administration: `platform_administrators` gates the waitlist dashboard,
  account listing, audit log, and waitlist state changes.
- Workspace ownership: rename, member removal, ownership transfer, invitation issue
  and revoke, and workspace deletion (password re-authentication required).
- Sending email on behalf of a workspace: campaign queueing and newsletter delivery.
- Publishing to third-party social networks under a member's identity.
- Operational telemetry: `/api/internal/metrics` exposes delivery health counters.
- Supply chain: CI runs on `pull_request` and `push`; actions are pinned to commit
  SHAs; the deploy target is a container image built from this workspace.

## 3. Trust boundaries

- `network: public internet → Hub web routes` — unauthenticated session boundary.
- `network: public internet → Hub api routes` — no session, no CSRF, CORS-configured.
- `network: public internet → redirect service` — anonymous slug resolution.
- `network: public internet → marketing site` — static assets and the waitlist form.
- `network: Resend → /api/webhooks/resend` — third-party provider asserting delivery
  events, authenticated by HMAC signature only.
- `auth: unauthenticated request → authenticated session` — session cookie plus
  `Authenticate` middleware.
- `auth: authenticated session → verified account` — `RequireVerifiedEmail` gates
  every product route.
- `auth: authenticated session → platform administrator` — `require_admin` row check
  inside the same transaction as the privileged read or write.
- `tenant: workspace A context → workspace B data` — enforced by membership joins on
  `workspace_memberships` in every product query.
- `role: workspace member → workspace owner` — enforced by `require_owner` in the
  workspace aggregate.
- `capability: anonymous → media blob` — encrypted, expiring image grant.
- `capability: anonymous → newsletter subscription state` — confirmation and
  unsubscribe tokens.
- `tool: app process → shell or filesystem` — no process spawning, no `unsafe`, no
  shell interpolation in this repository.
- `build: CI → release artifact` — pinned actions, read-only token permissions,
  `pnpm audit` gate.

## 4. Attacker-controlled inputs

| Input class | Accepted by | Closest control |
| --- | --- | --- |
| HTTP request bodies (JSON/form) | all web handlers, `laravel::input` structs | Typed validation, `#[validate(authenticated)]`, per-field bounds |
| Query strings and path parameters | `Params<T>`, `Query<T>` | Typed deserialization; workspace scope re-derived from the session user, never from the request |
| Session cookie and CSRF token | `web` middleware group | `PreventRequestForgery` in the `web` group; session cookie `http_only`, `SameSite=Lax` |
| Uploaded image bytes | `POST /w/{workspace}/media` | 5 MB cap, format sniffing restricted to JPEG/PNG, decode limits (4096px, 64 MB alloc) |
| Uploaded file name | `POST /w/{workspace}/media` | Rejects `/`, `\`, control characters, length > 255 (`apps/hub/src/media/mod.rs:35`) |
| Short-link slug and destination | `POST /w/{workspace}/links` | Slug charset and length allowlist, `http`/`https` only, no embedded credentials, no control characters (`crates/links-core/src/domain.rs:59-69`) |
| Newsletter subscriber address | public signup form and workspace members | Address validation, per-address advisory lock, global suppression check, confirmation required before `subscribed` |
| Workspace invitation token | `POST /workspaces/invitations/accept` | 32 random bytes, sha256 digest stored, bound to the invited email, 24 h expiry, single use |
| Password reset token | `POST /reset-password` | Framework-managed, single use |
| OAuth `state` and `code` | `GET /oauth/{provider}/callback` | 32 random bytes in the session, compared with the session and the bound user, 10 min expiry |
| Resend webhook body and headers | `POST /api/webhooks/resend` | Svix-style HMAC over `id.timestamp.payload`, 300 s clock window, base64 `whsec_` key, `event_id` replay dedupe, 64 KB body cap |
| Metrics bearer token | `GET /api/internal/metrics` | HMAC comparison against a token of at least 32 characters |
| Metric scrape target | Prometheus | Same bearer token path |
| Git refs, branch names, commit messages | CI workflows | Actions pinned to SHAs, `permissions: contents: read` |
| Arbitrary email address | `POST /api/waitlists/profile-tailors-launch/entries` | Format validation only; no ownership proof |
| Locale and consent flags | waitlist and subscription forms | Locale allowlist, explicit consent booleans |

## 5. Security invariants

The code MUST preserve:

1. Authentication and authorization decisions never depend on client-supplied identity.
   Every product handler resolves the actor from `Authenticated<User>` and re-checks
   workspace membership inside the same transaction as the data access.
2. Tenant isolation. A request authenticated as a member of workspace A cannot read or
   mutate workspace B's rows, including media blobs, campaign bodies, subscriber
   addresses, posts, and OAuth connections.
3. Platform administration requires the `platform_administrators` row for the acting
   user, checked inside the transaction that performs the privileged read or write.
4. Workspace deletion requires the owner role plus a successful password
   re-authentication.
5. Secrets, signing keys, access tokens, and capability tokens never leave trusted
   storage. OAuth tokens, media grants, unsubscribe grants, and recipient addresses are
   stored or transported encrypted with `APP_KEY` (AES-256-CBC with an HMAC-SHA256 MAC by
   default, or AES-256-GCM when `APP_CIPHER` selects it). Password hashes and
   `remember_token` are excluded from serialization.
6. Verification and reset tokens are stored as digests, are bound to the target
   identity, expire, and are single use.
7. Third-party webhooks are accepted only with a valid HMAC signature over a bounded
   timestamp window, and a replayed `event_id` has no effect.
8. Uploaded bytes never reach a filesystem path, a shell, or a database write as
   executable content. Content type is derived from the bytes, never from the client's
   declared type or file name.
9. User input cannot reach an internal network target. Outbound HTTP is restricted to
   fixed provider hosts, follows no redirects, and rejects non-HTTPS upload targets
   outside the provider domain.
10. Release artifacts and CI artifacts are not mutable by untrusted parties after
    signing; actions are pinned to immutable commit SHAs.
11. Consent decisions are recorded only with the subject's own action, and a
    suppression or unsubscribe is never reversible by an unauthenticated third party
    beyond the single address it names.

## 6. Repository-wide failure modes

The bug classes that would hurt most in this repository:

- Authorization bypass or IDOR across workspaces — the product's core promise is
  tenant isolation, and almost every table is workspace-scoped.
- Privilege escalation between the member and owner roles, and between a member and a
  platform administrator.
- Credential or OAuth token exposure — a leaked `social_connections.credential` or
  `APP_KEY` compromises every capability token in the system, since grants are
  encrypted with the application key.
- Cross-tenant PII leakage of subscriber email addresses.
- Unauthenticated abuse of mail-sending surfaces (confirmation mails, campaigns) for
  spam, phishing, or reputation damage to the customer's sending domain.
- Supply-chain compromise through CI, dependencies, or the deploy image.
- Availability loss in the redirect service and the queue worker, which are the
  request-driven paths most exposed to the public internet.
- Consent-integrity failure: recording marketing consent for an address that never
  consented.

## 7. Out-of-scope surfaces

- Test, fixture, and example code: `apps/hub/tests`, `e2e/`, `tests/scripts`,
  `*.test.ts`, `*.spec.mjs`.
- Generated and vendored output: `shared/web/coverage/`, `target/`, `node_modules/`,
  `apps/marketing/dist/`, `apps/hub/public/build`.
- Local-only developer tooling: the Astro dev-server middleware in
  `apps/marketing/astro.config.mjs` (`configureServer` only runs under `astro dev`),
  `compose.yaml` (local PostgreSQL with fixed local credentials), `.env.example`.
- Documentation snippets: `docs/`, `README.md`, `CONTRIBUTING.md`.

## 8. Assumptions and open questions

Assumptions this model relies on:

- TLS terminates at the edge, and the session cookie `secure` flag follows `APP_URL`
  starting with `https`.
- `APP_KEY` is a production secret with at least 32 random bytes. Every capability
  token and OAuth credential depends on it.
- `APP_DEBUG=false` in production. The shipped `.env.example` sets `APP_DEBUG=true`
  for local development.
- The database is reachable only by the application and by trusted operators.
- The Resend account is the only provider that calls `/api/webhooks/resend`.
- Prometheus scrapes `/api/internal/metrics` from inside the network.
- The `web` middleware group applies CSRF verification and the `api` group applies
  none, by design of `laravel-rust` 0.4.0.

Open questions for future scans:

- Is the redirect service deployed behind the same TLS terminator and rate limiter as
  the Hub, or directly to the internet?
- Which CORS origins are actually required on `api/*`? The configuration now answers
  only the origins named in `CORS_ALLOWED_ORIGINS`.
- Sending a newsletter campaign to the whole subscriber list is an owner action; the
  product confirmed it during the remediation pass.
- Do the deployment manifests set `SESSION_SECURE_COOKIE` at the edge? The application
  sends the `Content-Security-Policy`, the `Referrer-Policy`, and HSTS itself.
- Which social providers and provider endpoints are enabled in each environment, and
  is the `simulated` publishing driver ever reachable outside local and testing
  environments?
- Are operational logs (tracing) shipped to a third party, and does that pipeline
  apply the same redaction as `shared/web/utils/sentry-sanitizer.ts`?
