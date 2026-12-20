# Security Audit Report — profile-tailors-hub `main`

- Scan id: `daf24cf_20261220T083147Z`
- Target: branch `main` at commit `daf24cf` (identical to `origin/main`, clean working tree)
- Threat model: `artifacts/01_context/threat_model.md`
- Date: 2026-12-20

## Summary

The `main` branch is a well-defended codebase. Every product data path re-derives the
actor from the session, re-checks workspace membership or role inside the same
transaction as the data access, and binds every query parameter. There is no string-built
SQL, no process execution, no `unsafe`, and no raw-HTML sink in the frontend.

Eleven findings survived triage. None is critical or high. One needs a product decision
(F-01), six are low-severity and confirmed, and four are informational.

The status column reflects the state after the remediation pass that followed this scan. The
findings below describe the code as it stood at `daf24cf`, and each fixed finding names the
commit-free change that closed it in the "Remediation status" section at the end of this
report.

| ID | Finding | Severity | Status |
| --- | --- | --- | --- |
| F-01 | Newsletter subscriber and campaign management is authorized by membership, not by role | medium | fixed (owner-only) |
| F-02 | CORS allows any origin on the whole `api/*` group | low | fixed (allowlist) |
| F-03 | No security response headers on the Hub or the marketing site | low | fixed (partly, see correction) |
| F-04 | Short-link slugs share one global namespace across workspaces | low | open (needs product decision) |
| F-05 | The public redirect service performs one database write per request, without rate limiting | low | fixed (throttled) |
| F-06 | Newsletter unsubscribe capability tokens never expire | low | fixed (one-year expiry) |
| F-07 | Media image grants travel in the URL path with no `Referrer-Policy` | low | fixed |
| F-08 | OAuth `state` is compared with a non-constant-time comparison | informational | fixed |
| F-09 | `.env.example` ships `APP_DEBUG=true` and `SESSION_ENCRYPT=false` | informational | fixed |
| F-10 | Public endpoints record marketing consent for addresses they cannot prove | informational | open (needs legal decision) |
| F-11 | Any workspace member can read the workspace subscriber list | informational | open (needs product decision) |

---

## F-01 — Newsletter management is authorized by membership, not by role

**Severity:** medium · **Status:** needs_review (product decision required)

Every other privileged workspace operation requires the owner role. Newsletter
operations require only membership.

Evidence:

- `apps/hub/src/newsletters/mod.rs:98` — the shared newsletter authorizer checks
  membership only:
  ```sql
  SELECT w.id FROM workspaces w JOIN workspace_memberships m ON m.workspace_id=w.id
  WHERE w.id=$1 AND w.archived_at IS NULL AND m.user_id=$2 FOR UPDATE OF w,m
  ```
- `apps/hub/src/workspaces/domain.rs:174`, `:181`, `:194`, `:271`, `:317` — rename,
  member removal, ownership transfer, invitation issue, and invitation revoke all call
  `require_owner(actor)`.
- The same membership-only authorizer gates `subscribe` (`newsletters/mod.rs:169`),
  `suppress` (`:197`), `save` (`:213`), and `queue_campaign` (`:248`).

Impact: a member who is not the owner can unsubscribe any subscriber of the workspace
and queue a campaign to the entire subscriber list. The campaign is sent from the
workspace's own sending identity and domain, so the abuse lands on the customer's
reputation. It also lets a member suppress a colleague's subscriber record.

This is inconsistent with the rest of the privilege model rather than obviously wrong:
`Role::Member` may be intended as "can publish content", and the domain aggregate
treats sending as an owner action everywhere else.

Recommendation: decide explicitly. If campaigns and subscriber suppression are owner
actions, extend the authorizer to check `role = 'owner'` for `queue_campaign` and
`suppress`. If members are intended to send, document it in the workspace role model
and add an audit event, because the current audit trail (`platform_audit`, outbox
events) does not record who sent a campaign.

## F-02 — CORS allows any origin on the whole `api/*` group

**Severity:** low · **Status:** confirmed

`apps/hub/src/config/cors.rs:8-15`:

```rust
paths: vec!["api/*".to_owned()],
methods: Allowed::Any,
origins: Allowed::Any,
headers: Allowed::Any,
credentials: false,
```

The `api` group carries the waitlist signup endpoint, the Resend webhook, the metrics
endpoint, and the version endpoint (`apps/hub/src/routes/api.rs:20-38`).

Impact: `credentials: false` keeps the session cookie out of cross-origin requests, so
this is not a session-theft vector and the HMAC-protected webhook is unaffected. The
real effect is that any website can drive the unauthenticated waitlist endpoint on the
customer's behalf — spam, list poisoning, and inflated waitlist numbers — and can read
the JSON responses of the public API endpoints.

Recommendation: replace `Allowed::Any` with the explicit origins that actually consume
the API (the marketing site origin), and drop `methods`/`headers` to the real set.

## F-03 — No security response headers

**Severity:** low · **Status:** confirmed · **Partly corrected, see below**

A repository-wide search for `Content-Security-Policy`, `X-Frame-Options`, and
`Strict-Transport-Security` returns no matches in Rust, HTML, TypeScript, Astro, or
workflow files. `apps/marketing/public/_headers` sets only
`Access-Control-Allow-Origin: *` for the two changelog JSON files.

Evidence:
- `apps/hub/resources/views/app.html` — the document shell sets no meta CSP and the
  response sets no security headers.
- `apps/hub/src/http/handlers/media.rs:57-59` — the media response sets
  `content-type`, `cache-control`, and `x-content-type-options`, but no
  `frame-ancestors` and no CSP.
- `apps/marketing/public/_headers` — 6 lines, CORS only.

Impact: the authenticated Hub can be framed by a third-party site, which is the
precondition for clickjacking on destructive actions (workspace deletion, campaign
send). There is no CSP to contain an injected markup or an unexpected script sink.

Recommendation: set `Content-Security-Policy` with `frame-ancestors 'none'`,
`X-Frame-Options: DENY`, `Referrer-Policy: strict-origin-when-cross-origin`, and
`Strict-Transport-Security` at the edge for both the Hub and the marketing site. The
Hub already sends `referrer-policy: no-referrer` on sensitive pages
(`apps/hub/src/http/handlers/auth.rs:81-84`), which is a good local pattern to extend.

### Correction to F-03

The first pass of this finding searched the repository only and missed the framework's
global middleware. `laravel-rust` installs `SecurityHeaders` as global middleware
(`laravel-rust-http-0.4.0/src/http/middleware/security.rs`), and it adds
`X-Frame-Options: SAMEORIGIN` and `X-Content-Type-Options: nosniff` to every response,
including error pages and files served from `public/`. The Hub was therefore not
framable by a third-party site, and the "clickjacking on destructive actions" impact
above is wrong as written.

What is still true after the correction:

- The framing posture was `SAMEORIGIN`, which permits a same-origin frame. The Hub now
  sends `X-Frame-Options: DENY` and a `frame-ancestors 'none'` policy.
- There was no `Content-Security-Policy`, no `Referrer-Policy`, and no
  `Strict-Transport-Security` on any Hub response.
- The marketing site sent no security header at all.

The corrected impact is the missing CSP, the missing `Referrer-Policy`, the missing HSTS,
and the same-origin framing allowance. The remediation is described in the "Remediation
status" section.

## F-04 — Short-link slugs share one global namespace across workspaces

**Severity:** low · **Status:** confirmed

`crates/links-core/src/infrastructure.rs:104` inserts with
`ON CONFLICT(slug) DO NOTHING`, and the store maps the empty result to
`LinkError::Conflict`. The slug rule lives in `crates/links-core/src/domain.rs:87-96`
and has no workspace scope.

Impact: a member of workspace A can reserve a slug that workspace B wants, and the
conflict surfaces as a 409 without revealing whether the slug exists elsewhere. There
is no data leak; the impact is cross-tenant availability on a shared namespace, and it
is also a squatting vector for a link shortener whose slugs appear in published
profiles.

Recommendation: namespace the uniqueness constraint by workspace, or reserve the global
namespace explicitly for a curated set of slugs.

## F-05 — The redirect service writes a row per request, without rate limiting

**Severity:** low · **Status:** confirmed

`apps/links-redirect/src/lib.rs:22-36` serves `GET /{slug}` with no throttle
middleware. Each hit reaches `crates/links-core/src/infrastructure.rs:149`:

```sql
UPDATE short_links SET clicks=clicks+1 WHERE slug=$1 AND NOT archived
```

Impact: this is the only anonymous, always-writing database path in the product. A
single client can generate sustained write load, row contention on the hot link, and
click-count inflation. The endpoint is also a good amplification target for a
denial-of-service against PostgreSQL.

Recommendation: rate-limit the redirect service at the edge and at the application,
and move the counter to an append-only or asynchronously aggregated structure so the
hot path does not update the same row on every hit.

## F-06 — Newsletter unsubscribe capability tokens never expire

**Severity:** low · **Status:** confirmed

`apps/hub/src/newsletters/unsubscribe.rs:6-13`:

```rust
struct Grant { workspace: u64, subscriber: u64 }
pub fn link_token(workspace: u64, subscriber: u64) -> laravel::Result<String> { ... }
```

The grant carries no expiry. This is inconsistent with the two sibling capabilities:
the media grant expires in 300 seconds (`apps/hub/src/media/mod.rs:153-160`) and the
subscription confirmation expires in 24 hours
(`apps/hub/src/newsletters/public.rs:92`).

Impact: bounded. The token is encrypted and can only suppress the single subscriber it
names, so the worst case is that a leaked or archived link permanently suppresses one
address. The absence of an expiry also means a token recovered from an old email, a
mailbox compromise, or a log archive stays valid forever.

Recommendation: add an `expires` field with a long but finite lifetime, matching the
consent token, and reject expired grants.

## F-07 — Media image grants travel in the URL path with no `Referrer-Policy`

**Severity:** low · **Status:** confirmed

`apps/hub/src/http/handlers/media.rs:73-76` serves the grant from the path segment
`/delivery/images/{grant}`. The response sets `content-type`, `cache-control: private,
no-store`, and `x-content-type-options: nosniff` (`media.rs:57-59`) but no
`referrer-policy`.

Impact: the grant is a bearer capability with a five-minute lifetime, and the endpoint
re-checks membership (`apps/hub/src/media/mod.rs:162-175`). A page that loads a
third-party resource while displaying an image served from this route would leak the
grant in the `Referer` header. The window is short and the blast radius is one file.

Recommendation: add `referrer-policy: no-referrer` to the media response, the same way
the authentication pages already do.

## F-08 — OAuth `state` is compared without a constant-time comparison

**Severity:** informational · **Status:** confirmed

`apps/hub/src/http/handlers/publishing.rs:147`:

```rust
|| state != query.state
```

The state is 32 bytes of `getrandom` output rendered as hex
(`publishing.rs:116-118`), so a timing oracle over the network against a 256-bit
secret is not practically exploitable. The framework's own CSRF comparison uses
`subtle::ConstantTimeEq`
(`laravel-rust-http-0.4.0/src/session/forgery.rs`), so the project already has the
pattern available.

Recommendation: compare the state with a constant-time helper for consistency and to
remove the argument from review cycles.

## F-09 — `.env.example` ships debug and unencrypted-session defaults

**Severity:** informational · **Status:** confirmed

`apps/hub/.env.example:4` sets `APP_DEBUG=true` and `:20` sets `SESSION_ENCRYPT=false`.
The example is the file an operator copies to a new environment.

Impact: if the file is copied into a production deployment unchanged, `APP_DEBUG`
exposes stack traces and internal detail on error pages, and the database session
driver stores session payloads in cleartext in the `sessions` table.

Recommendation: ship `.env.example` with `APP_DEBUG=false` and a comment stating that
the local value must be raised only for local development.

## F-10 — Public endpoints record marketing consent for addresses they cannot prove

**Severity:** informational · **Status:** confirmed

- `apps/hub/src/platform/mod.rs:27` — `join` accepts any syntactically valid address
  and records `marketing_consent` from the request body.
- `apps/hub/src/newsletters/public.rs:25` — `request` accepts an address and sends a
  confirmation mail to it.

Impact: an unauthenticated third party can submit a victim's address and cause mail to
be sent to them, and can record marketing consent for an address whose owner never
consented. The newsletter path is the better behaved of the two: the subscriber stays
`pending` until the address owner confirms (`newsletters/public.rs:269-286`), and the
waitlist path is an explicit marketing-consent record with no confirmation step. The
waitlist endpoint is throttled to 5 requests per minute
(`apps/hub/src/routes/api.rs:14-18`).

Recommendation: treat the waitlist `marketing_consent` column as "the submitter
requested marketing for this address", and either add a confirmation step for the
waitlist or document the legal basis in the privacy policy, which already ships as
`apps/marketing/src/pages/privacy.astro`.

## F-11 — Any workspace member can read the workspace subscriber list

**Severity:** informational · **Status:** confirmed

`apps/hub/src/newsletters/mod.rs:122-158` returns subscriber rows — email address, consent
source, consent timestamp, and status — for every workspace member, and the members
list is rendered in the Inertia props at
`apps/hub/src/http/handlers/newsletters.rs:38-60`.

Impact: subscriber email addresses are personal data. A member of a shared workspace can
read the full subscriber list. This is the same privilege question as F-01 and should be
resolved together with it.

---

## Controls verified as working

These were checked and hold. They are the reason no finding reaches high severity.

| Control | Evidence |
| --- | --- |
| Session cookie is `http_only`, `SameSite=Lax`, `secure` follows `APP_URL` | `laravel-rust-core-0.4.0/src/config/session.rs:61-67` |
| CSRF verification on every state-changing web route | `PreventRequestForgery` in the `web` group, `laravel-rust-http-0.4.0/src/session/forgery.rs` |
| Password policy 12–72 bytes, bcrypt-compatible | `apps/hub/src/identity/domain.rs:24-27` |
| Password reset does not reveal account existence | `apps/hub/src/http/handlers/auth.rs:190-197` |
| Invite and reset tokens are not flashed to the session | `apps/hub/src/app.rs:25` |
| Capability tokens and OAuth tokens encrypted under `APP_KEY` (AES-256-CBC with an HMAC-SHA256 MAC by default, AES-256-GCM when `APP_CIPHER` selects it) | `apps/hub/src/media/mod.rs:153-160`, `apps/hub/src/publishing/application.rs:102` |
| Password hash and remember token never serialized | `apps/hub/src/models/user.rs:12-15` |
| Invitation token: 32 random bytes, sha256 at rest, email-bound, 24 h, single use | `apps/hub/src/workspaces/laravel_adapter.rs:431-478` |
| Workspace deletion needs owner plus password re-authentication | `apps/hub/src/workspaces/domain.rs:254-263` |
| Platform admin check inside the privileged transaction | `apps/hub/src/platform/mod.rs:45-52` |
| Uploads: 5 MB cap, JPEG/PNG by sniffing, 4096 px and 64 MB decode limits, name sanitized | `apps/hub/src/media/mod.rs:16-32` |
| Webhook: HMAC over `id.timestamp.payload`, 300 s window, replay dedupe, 64 KB cap | `apps/hub/src/newsletters/infrastructure/resend_webhook.rs:133-166` |
| Outbound HTTP restricted to provider hosts with redirects disabled and HTTPS-only upload target | `apps/hub/src/publishing/infrastructure.rs:38-44`, `:197` |
| Every product query binds parameters; no string-built SQL | `crates/links-core/src/infrastructure.rs`, `apps/hub/src/newsletters/mod.rs`, `apps/hub/src/publishing/application.rs` |
| CI actions pinned to commit SHAs with read-only token permissions | `.github/workflows/ci.yml:8-9`, `:39`, `:95` |
| No PII in application tracing statements | `apps/hub/src/**` tracing call sites |
| Frontend has no raw-HTML sink | no `v-html`, `innerHTML`, or `eval` in product sources |

## Recommended order of work

1. Resolve F-01 and F-11 as a product decision on the member role, then implement.
2. Add the response headers from F-03 at the edge.
3. Narrow the CORS origins in F-02.
4. Add expiry to the unsubscribe grant in F-06 and `Referrer-Policy` to the media
   response in F-07.
5. Rate-limit the redirect service in F-05 and decide on the slug namespace in F-04.
6. Take the low-cost hygiene items: F-08, F-09.

---

## Remediation status

The fixes below were applied on top of `daf24cf` with test-driven development: every
behavior change started with a failing test and now ships with its passing counterpart.

| ID | Change | Evidence |
| --- | --- | --- |
| F-01 | `queue_campaign` and `suppress` now require the owner role. The check runs in the same transaction as the write and answers 404 for a non-member, 403 for a member who is not the owner. The Vue page hides both actions for members. | `apps/hub/src/newsletters/mod.rs` (`authorize_owner`), `apps/hub/tests/newsletter_authorization.rs`, `apps/hub/tests/frontend/newsletter-owner-actions.test.mjs` |
| F-02 | The browser may only read answers from `api/*` for the origins in `CORS_ALLOWED_ORIGINS`. A request from an unlisted origin is still answered, but the answer carries no `Access-Control-Allow-Origin` header, so the browser refuses to share it with the calling page. The allowed methods are `GET`, `POST`, `OPTIONS` and the allowed headers are `Accept`, `Content-Type`. The default is same-origin only. | `apps/hub/src/config/cors.rs`, `apps/hub/tests/api.rs` |
| F-03 | The Hub sends `Content-Security-Policy` with a per-request nonce, `X-Frame-Options: DENY`, `Referrer-Policy: strict-origin-when-cross-origin`, `X-Content-Type-Options: nosniff`, `Permissions-Policy`, and `Strict-Transport-Security` on secure responses. The marketing site sends its own, weaker policy at the edge: `frame-ancestors`, `object-src` and `base-uri`, without a nonce and without a `script-src`. | `apps/hub/src/http/middleware/response_headers.rs`, `apps/hub/resources/views/app.html`, `apps/marketing/public/_headers`, `apps/hub/tests/security_headers.rs` |
| F-05 | The redirect route is throttled to 60 requests per minute per client. | `apps/links-redirect/src/lib.rs`, `apps/links-redirect/tests/throttle.rs` |
| F-06 | Unsubscribe capability links carry an expiry and stop working one year after they were issued. The unsubscribe form says the link expired. | `apps/hub/src/newsletters/unsubscribe.rs`, `apps/hub/tests/newsletter_capabilities.rs` |
| F-07 | Media image responses send `referrer-policy: no-referrer`. | `apps/hub/src/http/handlers/media.rs`, `apps/hub/tests/media.rs` |
| F-08 | The OAuth `state` comparison is constant-time. | `apps/hub/src/publishing/oauth.rs`, `apps/hub/src/http/handlers/publishing.rs` |
| F-09 | `.env.example` ships `APP_DEBUG=false` and `SESSION_ENCRYPT=true`, and the README explains that local development raises `APP_DEBUG`. | `apps/hub/.env.example`, `README.md` |

### Residual gaps

- **F-04** stays open. The slug namespace is global by design, and making it per-workspace
  changes the public redirect contract, so it needs a product decision.
- **F-10** stays open. The waitlist consent basis is a legal decision.
- **F-11** stays open. Whether a member may read the subscriber list is a product decision.
- The marketing site does not send the Hub's nonce-based policy. Its own edge policy restricts
  framing, plugins, and base URLs, but not scripts. A full `script-src` policy needs Astro's
  hash-based CSP, which cannot cover the Shiki inline styles the changelog uses and the
  third-party analytics loader.
- The redirect service counts its throttle in the cache store, which defaults to `memory`.
  A deployment with more than one instance must set `CACHE_STORE` to a shared store.
