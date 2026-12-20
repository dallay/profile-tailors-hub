# Finding Discovery Report — profile-tailors-hub

- Scan id: `daf24cf_20261220T083147Z`
- Commit: `daf24cf` (branch `main`, equals `origin/main`)
- Threat model: `artifacts/01_context/threat_model.md`
- Method: manual source review, static pattern search, and trust-boundary tracing.

## Coverage ledger

| Surface | Files reviewed | Status | Notes |
| --- | --- | --- | --- |
| Hub routing and middleware | `apps/hub/src/routes/web.rs`, `apps/hub/src/routes/api.rs`, `apps/hub/src/app.rs` | reviewed | Route-level auth gates verified |
| Authentication | `apps/hub/src/http/handlers/auth.rs`, `apps/hub/src/identity/*` | reviewed | Password policy, enrollment, enumeration resistance |
| Authorization core | `apps/hub/src/workspaces/domain.rs`, `apps/hub/src/workspaces/laravel_adapter.rs` | reviewed | Owner/member model, invitation flow, deletion re-auth |
| Tenant scoping | `apps/hub/src/newsletters/mod.rs`, `apps/hub/src/publishing/application.rs`, `crates/links-core/src/infrastructure.rs` | reviewed | Membership joins inside transactions |
| Media | `apps/hub/src/media/mod.rs`, `apps/hub/src/http/handlers/media.rs` | reviewed | Upload validation, decode limits, grant tokens |
| Newsletters public | `apps/hub/src/newsletters/public.rs`, `apps/hub/src/newsletters/unsubscribe.rs`, `apps/hub/src/newsletters/delivery.rs` | reviewed | Confirmation, suppression, capability grants |
| Webhooks | `apps/hub/src/newsletters/infrastructure/resend_webhook.rs`, `apps/hub/src/newsletters/webhook.rs` | reviewed | HMAC verification, replay dedupe |
| Publishing / OAuth | `apps/hub/src/http/handlers/publishing.rs`, `apps/hub/src/publishing/infrastructure.rs`, `apps/hub/src/publishing/threads.rs` | reviewed | State, token storage, outbound host allowlist |
| Platform administration | `apps/hub/src/platform/mod.rs`, `apps/hub/src/http/handlers/platform.rs` | reviewed | Admin gate inside transaction |
| Redirect service | `apps/links-redirect/src/lib.rs`, `crates/links-core/src/domain.rs` | reviewed | Destination validation, slug rules |
| Media dedup / CAS | `crates/media-dedup/src/lib.rs`, `crates/media-dedup/src/local_cas.rs` | reviewed | Path construction, digest identity |
| Configuration | `apps/hub/src/config/cors.rs`, `apps/hub/src/config/services.rs`, `apps/hub/.env.example` | reviewed | CORS, secret sources, debug flags |
| Frontend rendering | `apps/hub/resources/js/**` | reviewed | No `v-html`, no raw HTML sinks |
| Marketing site | `apps/marketing/**` | reviewed | Static build, waitlist form, `_headers` |
| Shared web | `shared/web/**` | reviewed | Consent storage, Sentry sanitizer |
| CI and workflows | `.github/workflows/*.yml` | reviewed | Pinned actions, token permissions |
| Out of scope | `apps/hub/tests`, `e2e/`, `tests/`, `*.test.ts`, `shared/web/coverage/` | not_applicable | Developer-only surfaces |

## Negative searches performed

| Pattern | Result |
| --- | --- |
| SQL built by string interpolation (`format!` into a query) | No matches |
| `std::process::Command`, `unsafe` | No matches in product code |
| `v-html`, `innerHTML` in Vue sources | No matches outside tests |
| `eval`, `new Function` in production code | No matches outside tests |
| Hardcoded secrets | No matches; all secrets read from environment sections |
| `Content-Security-Policy`, `X-Frame-Options`, HSTS | No matches in the repository. Correction: the `laravel-rust` framework ships global `SecurityHeaders` middleware that adds `X-Frame-Options: SAMEORIGIN` and `X-Content-Type-Options: nosniff` to every response, so the repository search alone understated the framing protection. |

## Candidates produced

Eleven candidates were produced and classified. None met the `confirmed` bar for
critical or high severity: every product data path re-derives the actor from the
session and re-checks membership or role inside the same transaction as the data
access, and every outbound request targets a fixed provider host with redirects
disabled.

| Candidate | Class | Verdict | Detail |
| --- | --- | --- | --- |
| Newsletter management authorized by membership, not role | Privilege model | needs_review | Report F-01 |
| CORS allows any origin on `api/*` | Misconfiguration | confirmed (low) | Report F-02 |
| No security response headers | Missing hardening | confirmed (low) | Report F-03 |
| Global short-link slug namespace | Cross-tenant availability | confirmed (low) | Report F-04 |
| Redirect service writes a row per request, no rate limit | Availability | confirmed (low) | Report F-05 |
| Unsubscribe capability token never expires | Token lifecycle | confirmed (low) | Report F-06 |
| Image grant carried in URL without `Referrer-Policy` | Token leakage | confirmed (low) | Report F-07 |
| OAuth `state` compared without constant time | Crypto hygiene | informational | Report F-08 |
| `.env.example` ships `APP_DEBUG=true`, `SESSION_ENCRYPT=false` | Configuration | informational | Report F-09 |
| Public endpoints write consent for arbitrary addresses | Consent integrity | informational | Report F-10 |
| Workspace members can read subscriber PII | Authorization breadth | informational | Report F-11 |

## Controls verified as working

- Session cookie: `http_only` default true, `SameSite=Lax` default, `secure` derived
  from `APP_URL` (`laravel-rust-core-0.4.0/src/config/session.rs`).
- CSRF: `PreventRequestForgery` runs in the `web` group; the `api` group has no
  session, which is why the Resend webhook authenticates by HMAC instead.
- Passwords: 12–72 bytes enforced, bcrypt-compatible, no silent truncation
  (`apps/hub/src/identity/domain.rs:24`).
- Password reset and forgot-password responses do not reveal account existence
  (`apps/hub/src/http/handlers/auth.rs:186-194`).
- Sensitive fields excluded from flashing: `errors.dont_flash(["invite_token","token"])`
  (`apps/hub/src/app.rs:24`).
- Capability tokens and OAuth tokens encrypted under `APP_KEY` (AES-256-CBC with an
  HMAC-SHA256 MAC by default, or AES-256-GCM when `APP_CIPHER` selects it).
- Password hash and `remember_token` excluded from serialization
  (`apps/hub/src/models/user.rs:12-15`).
- Invitation tokens: 32 random bytes, sha256 digest at rest, bound to the invited
  email, 24 h expiry, single use.
- Uploaded media: 5 MB cap, JPEG/PNG only by content sniffing, decode limits of
  4096 px and 64 MB allocation, file name rejects separators and control characters.
- Webhook verification: HMAC over `id.timestamp.payload`, 300 s clock window,
  replay blocked by the `newsletter_provider_events` unique key.
- Outbound HTTP: fixed provider hosts, `Policy::none()` for redirects, HTTPS-only
  upload target restricted to a `.linkedin.com` host.
- CI: actions pinned to commit SHAs, `permissions: contents: read`, `pnpm audit` in
  the pipeline.
- No PII in application tracing statements.
