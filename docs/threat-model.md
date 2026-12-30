# Profile Tailors Hub threat model

## Review context

This document describes the security boundaries and abuse cases visible in this repository. It is
a design-level threat model, not a penetration test or a guarantee that every implementation path
has been audited.

Review snapshot: 2026-12-25. The checkout was on `main`, with no commits in `main...HEAD`. The
requested branch-versus-`main` review could not be performed; this document models the checked-out
baseline and must be revisited against the intended branch before it is treated as branch approval.

## Scope and system boundary

In scope:

- `apps/hub`: the Rust/Laravel web application for accounts, workspaces, invitations, social
  publishing, media, short links, newsletters, public waitlist intake, and platform operations.
- `apps/links-redirect` and `crates/links-core`: public short-link resolution and shared link rules.
- `apps/marketing`: public Astro site and its optional calls to the Hub waitlist endpoint.
- `infra/`: local Compose services and monitoring configuration, as deployment assumptions that
  affect development security.

The repository does not define a production deployment topology. Hosted compute, TLS termination,
network policy, identity provider, secrets manager, database/queue configuration, backups, and
provider accounts must be assessed separately. External provider internals and organizational
controls are also out of scope.

## System and trust boundaries

1. Public visitors and signed-in members use a browser to reach the Hub web/API routes. Marketing
   pages are public and can optionally submit waitlist data to the Hub.
2. The Hub web process authenticates members and enforces workspace and row-level access before
   reading or changing application data. PostgreSQL stores account, workspace, content, subscriber,
   and operational records.
3. Queue workers and the scheduler share the Hub data store and can cause external delivery,
   including scheduled social posts and newsletters. Session, cache, and queue backends are selected
   by runtime configuration.
4. The Hub exchanges data with mail/Resend and LinkedIn/Threads. Resend also calls the public webhook
   endpoint. Domain verification uses external DNS answers.
5. The separate public redirect process reads the shared PostgreSQL database and sends a browser
   redirect to a link destination. It does not fetch the destination on the server.
6. Local Compose is a developer environment, not a production boundary. `infra/README.md` explicitly
   states that production deployment is not defined here.

## Assets and security goals

| Asset                                                                                        | Security goal                                                                                            |
|----------------------------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------|
| Account passwords, verification/reset tokens, and session identifiers                        | Prevent account takeover and session replay; avoid leaking credentials in logs, URLs, or browser caches. |
| Workspace membership, invitations, and role state                                            | Prevent cross-workspace reads, writes, invitations, and privilege escalation.                            |
| Posts, schedules, uploaded images, and connected social identities                           | Preserve confidentiality and ownership; prevent unauthorized edits, deletion, or publication.            |
| Newsletter subscribers, consent/suppression state, message content, and provider credentials | Protect personal data and API keys; prevent unsolicited sends, consent changes, and disclosure.          |
| Short-link destinations, custom domains, and click aggregates                                | Prevent unauthorized changes and abuse of the redirect service while preserving intentional redirects.   |
| `APP_KEY`, provider secrets, database credentials, and metrics token                         | Prevent decryption, impersonation, provider abuse, and operational data exposure.                        |
| Database, sessions, queues, outbox, logs, backups, and monitoring                            | Preserve integrity and availability; restrict access and retention to operational need.                  |

Security goals are tenant isolation, authenticated and authorized state changes, protection of bearer
secrets, bounded public input and resource use, and safe operation of outbound delivery and public
redirects.

## Relevant controls observed in source

- The Hub uses session-backed authentication. Account routes include throttles for login,
  registration, password recovery/reset, and verification; verified email is required for product
  routes. Open self-service registration is closed unless configured otherwise; invitation-based
  enrollment remains supported.
- Workspace membership and resource access are checked in application/database operations, not just
  from the workspace selected in the session. Publishing authorization is centralized in
  `apps/hub/src/publishing/access.rs`; workspace actions are implemented in
  `apps/hub/src/workspaces/laravel_adapter.rs`.
- OAuth callback state is generated with a cryptographically random value, kept in the session with
  a ten-minute expiry, compared in constant time, and bound to the user, provider, network, and
  delivery target (`apps/hub/src/http/handlers/publishing.rs`).
- Social credentials and workspace Resend API keys are encrypted before persistence and are not
  intended for browser serialization (`apps/hub/src/publishing/accounts.rs`,
  `apps/hub/src/newsletters/providers.rs`). This depends on protecting `APP_KEY`.
- Media upload is limited to JPEG/PNG, 5 MiB, 4096-pixel dimensions, and a 64 MiB decoder allocation
  cap. Media reads check workspace/author access; delivery grants are encrypted and expire after
  five minutes (`apps/hub/src/media/mod.rs`).
- Link destinations are parsed and restricted to HTTP(S), without embedded credentials or control
  characters (`crates/links-core/src/domain.rs`). Public redirects are an intentional open-redirect
  capability for links created by authorized workspace users, not a server-side URL fetch.
- The Resend webhook validates its HMAC signature and timestamp (five-minute skew), rejects
  oversized payloads, and is body-limited at the route. The metrics endpoint requires a configured
  bearer secret of at least 32 characters. CORS uses an explicit origin allowlist and disables
  credentials by default.
- Hub responses set a nonce-based Content Security Policy and browser security headers in
  `apps/hub/src/http/middleware/response_headers.rs`. HSTS is emitted when the request is secure or
  `APP_URL` is HTTPS. Authentication-related pages use `no-store` where implemented.
- Local PostgreSQL is bound to loopback in Compose, placed on the internal `database` network
  (shared only with the Dev Container) plus a dedicated `postgres-host-access` bridge for host
  loopback access, and kept off the shared `profiletailors` network (verified in CI). These are
  local-development protections only; do not infer production network isolation from them.

## Threat scenarios and mitigations

| Threat scenario                                                                                                                                                                                 | Existing controls                                                                                                                                                                               | Residual risk and required verification                                                                                                                                                                                                                                                                                        |
|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| **Cross-tenant access or IDOR:** a member changes workspace, file, post, campaign, or invitation identifiers to access another tenant's data or actions.                                        | Workspace membership and publishing row permissions are checked in server-side operations; hidden records can return `404`.                                                                     | Keep authorization checks adjacent to each data operation and add/maintain negative cross-workspace tests for every new resource and mutation. Do not treat UUIDs or session-selected workspace IDs as authorization.                                                                                                          |
| **Account takeover or session abuse:** password guessing, stolen sessions, recovery abuse, or cross-site state changes affect member or owner accounts.                                         | Password hashing and route-level throttles exist; recovery responses are account-independent; verified email gates product routes; Inertia pages expose a CSRF token.                           | Verify CSRF enforcement, session rotation, cookie `Secure`/`HttpOnly`/`SameSite` attributes, TLS termination, and trusted-proxy settings in the deployed framework/runtime. Consider stronger authentication for platform administrators and workspace owners.                                                                 |
| **Credential or token exposure:** database, backup, logs, process environment, or `APP_KEY` compromise exposes passwords, sessions, OAuth tokens, or provider keys.                             | Provider credentials and session payloads have encryption-related controls in the application configuration; user model fields skip password/remember-token serialization.                      | Store secrets outside source control, restrict access to runtime environment and backups, avoid logging tokens/PII, rotate compromised provider keys, and plan `APP_KEY` rotation/re-encryption. Encryption at rest does not protect against a compromised running application.                                                |
| **Public endpoint abuse:** bots use registration, waitlist, signup, confirmation, unsubscribe, image-grant, or redirect routes for spam, enumeration, resource exhaustion, or unwanted actions. | Several public routes have per-minute throttles; reset responses avoid account enumeration; public newsletter flows use confirmation/suppression states; upload and webhook bodies are bounded. | Confirm throttles use a shared, correctly keyed store behind the production proxy and remain effective across replicas. Monitor delivery and abuse; apply provider-side quotas and operational response procedures. Treat confirmation, unsubscribe, invitation, and image-grant URLs as bearer capabilities.                  |
| **OAuth callback substitution or account linking confusion:** an attacker replays or substitutes an authorization response to connect an account or publish through the wrong identity.         | Session-bound random state, expiry, provider/network/user checks, and delivery-target binding are enforced before exchange.                                                                     | Verify exact production redirect URI registration, TLS, provider scopes, code/token handling, and that authorization codes or credentials never enter logs/referrers. Use PKCE where supported by the provider flow.                                                                                                           |
| **Malicious or malformed media:** crafted images exhaust decoder resources, exploit parsing bugs, or are served as active content.                                                              | MIME is determined from decoded format rather than the client filename; JPEG/PNG, byte, dimension, and allocation limits are applied; served images use `nosniff` and private/no-store caching. | Keep image dependencies patched and test decompression/resource limits under the deployed memory budget. Keep original media private and do not widen content types without reviewing browser execution behavior.                                                                                                              |
| **Short-link phishing or reputation abuse:** an authorized user creates a link to a malicious destination; attackers exploit public redirects to disguise destinations.                         | Only authenticated workspace users manage links; destinations are restricted to HTTP(S), and inactive/expired links return `404`.                                                               | This is inherent in the product feature and is not prevented by URL parsing. Provide abuse reporting/takedown and rate controls appropriate to rollout; make the redirect domain and destination visible to users. The redirect process does not itself fetch destinations, so this path is not an SSRF primitive.             |
| **Forged or replayed provider events:** unauthenticated callers attempt to alter newsletter delivery/suppression state through the webhook.                                                     | Resend webhook HMAC verification, timestamp window, payload-size limit, and route body limit are present.                                                                                       | Keep webhook secrets private and rotated; ensure duplicate valid event delivery is idempotent and monitor rejected/failed events. Validate provider configuration against the exact production endpoint.                                                                                                                       |
| **Operational compromise or data-store pivot:** exposed database, queue, monitoring, or shared credentials allow access to multiple application contexts.                                       | Local Compose binds `db` to loopback via `postgres-host-access`, keeps it on internal `database` off `profiletailors`, and gates metrics with a bearer token.                                   | Production isolation is undefined here. Use least-privilege service identities/network rules, private metrics access, encrypted backups with tested restore, retention controls, and separation of development/production credentials. Do not expose local Grafana, Prometheus, WireMock, Mailpit, or database ports publicly. |
| **Misconfiguration or vulnerable dependency:** an unsafe production setting or vulnerable transitive package undermines otherwise-correct controls.                                             | Security headers and explicit CORS configuration exist. `cargo audit` and `pnpm audit --prod` were run for this snapshot.                                                                       | Keep lockfiles and advisory checks in CI; scanners do not assess first-party logic or production configuration. Confirm `APP_DEBUG` is off, `APP_KEY` is unique, HTTPS is enforced, secrets are provisioned securely, and public/dev endpoints are disabled or protected as appropriate.                                       |

## Operational security checklist

Before a hosted deployment, verify at minimum:

- HTTPS at every public boundary, correct reverse-proxy trust configuration, secure session-cookie
  attributes, CSRF behavior, and HSTS behavior with the actual `APP_URL` and proxy setup.
- Private database, session, cache, and queue access; least-privilege credentials; encrypted and
  access-controlled backups; retention and restore procedures.
- Secret-manager delivery and rotation for `APP_KEY`, OAuth client secrets, Resend keys/webhook
  secret, and metrics bearer token. Never commit live `.env` files or monitoring secrets.
- Rate-limit behavior across replicas, request-size limits at the edge, egress restrictions for
  provider integrations, and non-public monitoring/admin surfaces.
- Production-safe error handling/logging, with no credentials, bearer URLs, subscriber addresses,
  or message content written unnecessarily to logs or traces.
- Abuse reporting and response for public newsletters and short links, including provider quotas,
  unsubscribe/consent behavior, and a private vulnerability-reporting channel described in
  `SECURITY.md`.

## Validation and limitations

- `cargo audit --json`: 482 locked Rust dependencies; zero known vulnerabilities in the advisory
  database snapshot used for this review.
- `pnpm audit --prod`: no known vulnerabilities reported.
- This review did not run a penetration test, inspect a live deployment, validate production
  middleware/proxy behavior, or establish that every authorization path has adequate tests.
- Re-run the branch comparison against the intended feature commit and update this model when
  authentication, tenant boundaries, data flows, external providers, or deployment topology change.
