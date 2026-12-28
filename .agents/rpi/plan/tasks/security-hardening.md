# Security Hardening — Findings F-01 to F-09

Source: `.security/scans/profile-tailors-hub/daf24cf_20261220T083147Z/report.md`
Target branch: `main` (commit `daf24cf`).

## Acceptance

- Only workspace `owner`s may queue a newsletter campaign or suppress a subscriber. Members keep listing, drafting, and
  subscriber creation.
- Unsubscribe capability links stop working after one year, and an expired link produces a friendly page instead of an
  error.
- Media image responses send `Referrer-Policy: no-referrer`, so a capability grant in the path never leaks to a third
  party.
- The Hub sends a nonce-based `Content-Security-Policy`, plus `Referrer-Policy: strict-origin-when-cross-origin` and
  `Strict-Transport-Security` on HTTPS responses.
- Cross-origin access to `api/*` is limited to an explicit origin allowlist, and CORS methods and headers are narrowed
  to the real set.
- The public redirect service rate-limits anonymous resolutions.
- The OAuth `state` parameter is compared in constant time.
- `.env.example` ships `APP_DEBUG=false` and `SESSION_ENCRYPT=true`.

## Out of scope (product decisions left open)

- F-04: the global short-link slug namespace stays as is; the redirect service resolves by slug alone, so per-workspace
  uniqueness needs a routing redesign.
- F-10: the waitlist consent flow keeps its current behaviour; it needs a legal basis decision, not a code change.

## Tasks

- [x] **RPI-001** — Owner-only authorization for campaign queueing and subscriber suppression.
- [x] **RPI-002** — One-year expiry for unsubscribe capability links.
- [x] **RPI-003** — `Referrer-Policy` on media image responses.
- [x] **RPI-004** — Constant-time comparison for the OAuth `state` parameter.
- [x] **RPI-005** — CORS origin allowlist from `CORS_ALLOWED_ORIGINS`, with narrowed methods and headers.
- [x] **RPI-006** — Content-Security-Policy with per-request nonce, plus `Referrer-Policy` and
  `Strict-Transport-Security`.
- [x] **RPI-007** — Rate limit for the public redirect service.
- [x] **RPI-008** — Safer defaults in `.env.example`.
- [x] **RPI-009** — Correct F-03 in the audit report and the threat model: the framework already sends
  `X-Frame-Options: SAMEORIGIN` and `X-Content-Type-Options: nosniff` globally.
- [x] **RPI-010** — Run the verification suite.

## Evidence

### RPI-001 — Owner-only campaign queueing and subscriber suppression

- `apps/hub/src/newsletters/mod.rs` — `authorize_owner` answers 404 for a non-member, 403 for a
  member who is not the owner, and 500 for an unknown role. `queue_campaign` and `suppress` call
  it inside the same transaction as the write.
- `apps/hub/tests/newsletter_authorization.rs` — 2 tests: a member is refused, an owner succeeds.
- `apps/hub/resources/js/pages/Newsletters.vue` — `isOwner` gates the send and the unsubscribe
  buttons. `apps/hub/tests/frontend/newsletter-owner-actions.test.mjs` asserts the gate.

### RPI-002 — One-year expiry for unsubscribe links

- `apps/hub/src/newsletters/unsubscribe.rs` — `LINK_TTL_SECONDS = 365 * 24 * 60 * 60`, the grant
  carries `expires_at`, and `open_link` returns `LinkState::{Valid, Expired, Invalid}`. Any bad
  state answers 404; the handler adds an `expired` flag for the valid case.
- `apps/hub/resources/js/pages/NewsletterUnsubscribe.vue` — shows "This link has expired".
- `apps/hub/tests/newsletter_capabilities.rs` — 3 tests: a fresh link works, an expired link does
  not, a tampered link does not.

### RPI-003 — `Referrer-Policy` on media images

- `apps/hub/src/http/handlers/media.rs` — the image response sends `referrer-policy: no-referrer`.
- `apps/hub/tests/media.rs` and the inline test in `apps/hub/src/media/mod.rs` assert the header.

### RPI-004 — Constant-time OAuth `state`

- `apps/hub/src/publishing/oauth.rs` — `state_matches` compares with `subtle::ConstantTimeEq`,
  with 3 unit tests. `apps/hub/src/http/handlers/publishing.rs` calls it.

### RPI-005 — CORS allowlist

- `apps/hub/src/config/cors.rs` — `#[config::section] fn cors(env: &Env) -> Cors` reads
  `CORS_ALLOWED_ORIGINS`, allows `GET`, `POST`, `OPTIONS` and the headers `accept` and
  `content-type`, and keeps credentials off. The default is same-origin only.
- `apps/hub/tests/api.rs` — 3 tests, including that an unlisted origin gets no shared answer (the request is still
  answered) and that a listed origin does.

### RPI-006 — Security response headers

- `apps/hub/src/http/middleware/response_headers.rs` — `security_headers` sets the CSP with a
  per-request nonce, `X-Frame-Options: DENY`, `Referrer-Policy: strict-origin-when-cross-origin`,
  `X-Content-Type-Options: nosniff`, `Permissions-Policy`, and HSTS on secure requests. A header
  the response already carries wins, so the media handler keeps its stricter
  `referrer-policy: no-referrer`.
- `apps/hub/src/app.rs` — the middleware is appended to the `web` and `api` groups.
- `apps/hub/resources/views/app.html` — the inline theme script carries the nonce.
- `apps/hub/tests/security_headers.rs` — 4 tests, including the nonce that the page carries.
- `apps/marketing/public/_headers` — the edge headers of the marketing site.

### RPI-007 — Redirect throttle

- `apps/links-redirect/src/lib.rs` — the `/{slug}` route carries
  `Throttle::per_minute(60).bucket("redirect")`.
- `apps/links-redirect/tests/throttle.rs` — the first 60 requests are not throttled, and a client
  that keeps hitting receives 429.

### RPI-008 — Safer defaults

- `apps/hub/.env.example` — `APP_DEBUG=false` and `SESSION_ENCRYPT=true`, both with a comment.
- `README.md` — the local setup explains that local development raises `APP_DEBUG`, because the
  Vite development server is only picked up while debugging is on.

### RPI-009 — Corrections to the audit artifacts

- `.security/scans/profile-tailors-hub/daf24cf_20261220T083147Z/report.md` — F-03 carries a
  correction: the framework's global `SecurityHeaders` middleware already sent
  `X-Frame-Options: SAMEORIGIN` and `X-Content-Type-Options: nosniff`, so the clickjacking
  impact was overstated. The status table and a "Remediation status" section record the outcome
  and the residual gaps.
- `.security/scans/profile-tailors-hub/threat_model.md` and the scan copy — the cipher claim now
  says AES-256-CBC with an HMAC-SHA256 MAC by default, or AES-256-GCM when `APP_CIPHER` selects
  it.
- `.security/scans/profile-tailors-hub/daf24cf_20261220T083147Z/artifacts/02_discovery/finding_discovery_report.md` —
  the negative-search row for the security headers now carries the same correction.

### RPI-010 — Verification

Run from the repository root on 2026-12-20, against `main` at `daf24cf` with the changes applied.

| Command                                                                                   | Result                                |
|-------------------------------------------------------------------------------------------|---------------------------------------|
| `cargo fmt --all -- --check`                                                              | clean                                 |
| `cargo clippy --all-targets -- -D warnings`                                               | clean                                 |
| `DATABASE_URL=postgres://postgres:postgres@127.0.0.1:5433/profiletailors cargo test --workspace` | exit 0, 31 test binaries, 0 failures  |
| `apps/hub/node_modules/.bin/vue-tsc --noEmit`                                             | clean                                 |
| `apps/hub/node_modules/.bin/vp check`                                                     | 542 files formatted, no lint warnings |
| `node --test tests/frontend/*.test.mjs` (from `apps/hub`)                                 | 48 tests, 48 pass, 0 fail             |

Not run: `bun check`, the first half of `pnpm types:check`, because `bun` is not installed in this
environment. The pnpm scripts themselves were not used, because the installed pnpm is 12.26.0 and
the project requires 12.29.0.

### Known gaps after this pass

- Unsubscribe links issued before this change carry no expiry and now answer 404. Existing
  subscribers need a new link, so the newsletter queue must send one.
- The redirect service counts its throttle in the cache store, which defaults to `memory`. A
  deployment with more than one instance must set `CACHE_STORE` to a shared store.
- The marketing site cannot carry a full `script-src` policy, because Astro's hash-based CSP does
  not cover the Shiki inline styles and the third-party analytics loader.
- F-04, F-10, and F-11 stay open: they need product or legal decisions.
