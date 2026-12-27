# Profile Tailors Hub readiness

The template is a reusable starting point, not a hosted service. A fresh clone should
provide an operator and a second user with separate personal spaces, one shared space,
and a UI whose counts and activity come from that space. The template does not charge
customers, track subscriptions, or ship product-specific data.

## Acceptance checks

- The fresh database migrates and the first operator can bootstrap without opening
  public enrollment. Local Compose requests a loopback binding; verify your Docker engine honors it. The smoke never publishes a PostgreSQL port.
- The operator can verify their mailbox and create a shared workspace.
- An invitee can enroll with an email-bound invite, verify independently, and see the
  shared workspace without seeing or selecting a private workspace that is not theirs.
- The dashboard reads current membership and only shows open invitation counts to the
  owner. Workspace activity is eventually consistent after the outbox runs.
- Logout removes access. Password reset and expiry, token consumption, tenant
  authorization, and transaction rollback are checked at the appropriate layer.
- CI runs syntax, unit/integration, frontend and Chromium smoke tests; local smoke
  uses its own database, mail log and loopback port.

The local smoke opts into public signup to provision its synthetic first owner; the
default policy and rejection of uninvited signups are separately covered by PostgreSQL
integration tests. Real invitation email delivery is not bundled: the owner shares a
single-use link, while account verification and recovery use the configured mail transport.

## Coordinated cutover for consent generations

Do not roll out this migration replica by replica. Old web processes can accept re-consent
without incrementing the generation or cancel newer consent via the old unsubscribe handler.
Old dispatchers can emit versionless grants that cannot unsubscribe later-generation readers.
The migration is additive, but neither failure is corrected by completing the rollout.

1. Verify and rehearse a restorable PostgreSQL backup; identify the exact new executable/image
   revision that includes both the migration and generation-aware routes and dispatcher. Freeze
   automatic restarts/deployments of the earlier release.
2. Close all write ingress (public, direct, internal and administrative traffic). Stop scheduling
   and claiming new deliveries. Drain in-flight web requests, queue workers, and every already
   running `newsletters:dispatch` command; wait for those commands to finish and exit. Stop all
   web replicas, dispatchers, queue workers and scheduler processes, including manual or external
   invocations. Verify no earlier-release processes or database transactions remain; if a worker
   cannot drain safely, do not migrate until its delivery outcome and transaction are reconciled.
3. Run `2026_12_30_000000_newsletter_consent_generation` once using the verified new release.
   Verify the non-null `BIGINT` generation column, zero default and non-negative constraint;
   verify backfill only sets generation one for pending rows with a retained unsubscribe marker.
   Confirm the stale-grant and current-grant behavior on an isolated restored copy with synthetic
   readers. Do not send live mail for these checks.
4. Start only the new web, queue, dispatch and scheduler processes. Check readiness and the exact
   revision on every replica before reopening ingress. If migration or verification fails, keep
   ingress closed and repair forward; never restart an earlier-release writer after migration.
   To stop advertising one-click, disable issuance via `NEWSLETTER_ONE_CLICK_ENABLED=false`
   while retaining the generation-aware handler for outstanding grants and their original TTL.

## Operator checklist before production

1. Set a canonical HTTPS `APP_URL`, an application key from a secrets store,
   `APP_ENV=production` and `APP_DEBUG=false`. Enable secure cookies and configure
   a trusted reverse proxy without trusting arbitrary forwarded headers. Keep registration
   closed unless the product requires self-service signup.
2. Use a private, backed-up PostgreSQL database, and shared database/Redis caches and
   sessions. Run schema changes once before rolling web replicas. A migration that renames or
   drops a column the running release still uses needs a coordinated deployment instead: stop
   the web processes, run the migration, and start the new release.
   `2026_12_20_010000_waitlist_marketing_request` is the first migration of that kind.
   `2026_12_30_000000_newsletter_consent_generation` requires the coordinated cutover below.
   Rehearse restoring a copy in an isolated environment before accepting real data.
   The subscriber-index migration (`2026_12_30_010000_newsletter_subscriber_indexes`)
   uses transactional PostgreSQL index builds for atomicity. It permits reads but
   holds a table lock that blocks subscriber writes until commit. Its five-second
   lock timeout bounds lock acquisition, not index build duration. Rehearse on an
   isolated data-size representative copy and schedule a write-drain window
   (including newsletter workers and webhooks) if the build would affect availability.
   A lock timeout rolls back both indexes; retry only once the blocker is understood.
3. Run a web process, a queue worker for mail and a scheduler for the outbox and
   workspace retention. Use a real authenticated mail transport instead of the log
   mailer; verify delivery on the deployed instance with approved test addresses.
4. Monitor health, failed queue jobs, old undispatched outbox events and dead letters
   (`outbox_events.failed_at`). Only replay a failed event after correcting the consumer;
   local projection writes are idempotent. Do not expose database, logs, or operational
   commands publicly.
5. Define retention for backups and operator logs. Do not log invitation or password
   reset URLs, credentials or session data. Do not turn on the development log mailer in
   production.
6. Name the real marketing origin in `CORS_ALLOWED_ORIGINS`, and nothing else. The
   marketing site posts its waitlist form to the Hub from the browser, so a missing or
   wrong origin breaks that form, and the same allowlist limits who can read answers from
   `api/*`.
7. Point `CACHE_STORE` at a shared store for every instance, the redirect process
   included. The redirect service counts its public throttle in the cache store, and the
   in-memory default gives each instance its own counter, so the effective limit grows
   with the number of replicas.

## Runbook: reissuing the unsubscribe links

An unsubscribe link carries a one-year expiry, so a link recovered from an old message
stops working on purpose. The links that were issued before that expiry landed carry no
expiry date, and the service reads them as expired: the link shows the expired page and
the request answers 404. The change is deliberate, and it needs an operator procedure.

1. Tell the workspace owner that the old links no longer work. The owner still records
   an unsubscribe from the workspace screen, and a subscriber can ask for it there.
2. To restore the normal path, resend the affected campaign. Copy its subject and body
   into a new draft and queue it: every delivery builds a fresh unsubscribe link, while
   the old message keeps pointing at the expired one. The resend reaches every
   subscribed contact of the workspace, not only the recipients of the old message.
3. Do not extend the old links. A capability that a mailbox or a log archive already
   holds must not gain a second year of life.

Payments, plan entitlements, product APIs, production DNS, and provider credentials
belong to the adopting application.
