# Profile Tailors Hub architecture

See the [system overview](system-overview.md) for C4 views, module boundaries, and route/data/event
contract maps.

## Repository layout

```text
apps/
  hub/             Laravel Rust with Vue/Inertia in resources/js
  links-redirect/  public short-link runtime
  marketing/       independently built Astro site
crates/            Rust libraries, never deployment roots
shared/            reusable web code and brand assets
```

Enforced by: cargo test · conventions::crates_are_libraries

The root holds the Cargo and pnpm workspaces, lockfiles, Compose database configuration, and CI.
Start Laravel from `apps/hub`, or set its external `APP_BASE_PATH` to that directory when
deploying the existing image layout differently. Keep the process working directory aligned with
the intended `.env`. No database ownership, runtime topology, or public routes change.

## First release

The Hub is a clean rebuild. No production data import, legacy credentials, DNS changes or
changes to Margindrop are required. The former Kotlin project provides product examples.
The Hub uses a Cargo workspace and a pnpm workspace. The package in `apps/hub` serves the
Vue/Inertia
console. A web process, a queue worker and a scheduler run the same Rust build.

The Hub is a modular monolith: identity, workspaces, Publishing, Links and platform operations
remain modules in the Laravel Rust application. Keep framework adapters at module boundaries;
domain/application/infrastructure layering is explicit where it exists, not a requirement to
replicate identical layers in every context. Keep the framework library named `app`; do not split
a product into a service until operational evidence justifies that boundary.

The intended first production rollout is LinkedIn text publishing. The current application code
also exposes Threads publishing and media controls; their availability in code does not decide the
product rollout. CI and routine tests use the simulated provider; live provider use requires
approved permissions and a controlled account. The PostgreSQL `publications` ledger is authoritative
for scheduled and delivery state. The scheduler dispatches queue jobs from that ledger, and workers
atomically claim ledger rows and record outcomes and outbox effects. Queue state is not the schedule
source of truth; ambiguous provider responses become `uncertain` and are not automatically resent.

| Existing capability                          | Decision                                                                                                                                               |
|----------------------------------------------|--------------------------------------------------------------------------------------------------------------------------------------------------------|
| Identity and Keycloak BFF                    | Use verified Hub accounts and private invitations. Revisit SSO when another console needs it.                                                          |
| Workspace navigation                         | Keep server-authorized membership, roles and the shared sidebar.                                                                                       |
| Social scheduler                             | Keep the intended production rollout LinkedIn-first; current code also exposes Threads publishing.                                                     |
| Media library and ideas                      | Media controls and post ideas exist in the current Publishing journey; decide separately whether to include them in a specific launch.                 |
| Astro marketing, waitlist and operator admin | Keep marketing/waitlist deployment separate; waitlist is build-time opt-in, and platform access is a separately granted role, not workspace ownership. |
| Analytics                                    | Defer until real measurements are available.                                                                                                           |

## Ownership

The active workspace is a navigation preference. Every publishing request uses the authenticated
account and workspace from the route. Drafts and credentials belong to that membership. The
workspace activity projection receives event names and identifiers only. Removing a membership
deletes its private posts, attempts and connection. Archiving cancels pending delivery and removes
connections. A request already handed off to a provider may complete after disconnect.

The browser renders /w/{workspace}/publishing. It submits JSON with the session CSRF token to
the posts, connect and disconnect subpaths. New posts require a stable request_key per composer.
Updates require the post ID and current revision. A stale write returns 409. Save, schedule,
publish, cancel and delete use the same domain transition rules. UTC epoch seconds are
authoritative.
The composer checks the chosen time zone and rejects ambiguous or nonexistent local times.

## Delivery

Images are limited to JPEG and PNG, 5 MiB and 4096 pixels per side. PostgreSQL stores
original bytes. BLAKE3 identifies exact copies within a workspace. Each upload creates
an independently owned reference, and the final reference deletion removes the bytes.
The image is retained while referenced by a post. Original metadata is preserved, so
users should remove location and other metadata before upload when appropriate. Backups
must include the database and application key. This initial storage design has no quota,
image transformation or streaming upload and should be load-tested before production.

Threads uses THREADS_DRIVER, THREADS_CLIENT_ID, THREADS_CLIENT_SECRET and
THREADS_REDIRECT_URI, with the callback /oauth/threads/callback. Simulation works only in
local or testing environments. Configure the Meta application with threads_basic and
threads_content_publish and validate the integration with an authorized account before
enabling live use. Threads retrieves images through a five-minute bearer URL under
/delivery/images/. Anyone possessing that URL can retrieve the image until expiration.
Exclude that path from access logs, tracing and analytics, and use an externally reachable
HTTPS APP_URL. The grant remains subject to current workspace membership.

Local and testing environments support PUBLISHING_DRIVER=simulated. The default without a
configured driver is draft-only. For a controlled live test configure the same settings on
all processes. Set PUBLISHING_DRIVER=linkedin, LINKEDIN_CLIENT_ID, LINKEDIN_CLIENT_SECRET
and LINKEDIN_REDIRECT_URI. Register the exact HTTPS callback at /oauth/linkedin/callback.
Enable [OpenID Connect](https://learn.microsoft.com/linkedin/consumer/integrations/self-serve/sign-in-with-linkedin-v2)
and [Share on LinkedIn](https://learn.microsoft.com/linkedin/consumer/integrations/self-serve/share-on-linkedin).
Keep APP_KEY stable. The OAuth flow binds a ten-minute state to the session, account and workspace.
The token is encrypted and requires reconnection on expiry. Keep callback query strings out of proxy
logs.
Live posts use PUBLIC visibility. Validate with an authorized account before opening access.

A publication row is the durable work record. Immediate actions dispatch after commit.
The scheduler runs publishing:dispatch every minute, including recovery of missed jobs.
A worker locks the record and checks membership, connection, driver, subject and expiry.
It commits the attempt before making the external request. Duplicate jobs skip claimed work.
The outbox projects identity and workspace activity separately. Publishing state changes also emit
`publishing.changed.v1`, but the current `workspace_activity::apply` consumer does not handle that
kind; see the [system overview](system-overview.md#http-and-event-contracts). No provider request
occurs inside the SQL transaction.

- Published records carry the provider ID. Simulated references start with simulated:.
- Rate limits get up to two delayed retries. Rejected requests need editing or reconnection.
- A lost response or a claim older than five minutes becomes uncertain. Check LinkedIn manually
  before creating a replacement. Never automatically resend an uncertain request.

Monitor the oldest due publication, stale attempts, failed jobs, outbox failures and scheduler
heartbeat. Stop dispatch and drain workers before rolling back a build. Retain the additive tables
and encrypted credentials. Reconcile outstanding claims before restarting delivery.

## Later milestones

1. Validate LinkedIn and Threads with controlled live accounts and measure memory, latency,
   storage growth and provider failure handling under representative traffic.
2. Expand Links with pagination and operational measurements as usage grows.
3. Bring over Astro content, consent, waitlist and platform administration.
4. Integrate Margindrop through explicit contracts. Keep existing embeds on their current origin.
   Keep Newsletters as a separate consent and delivery module; expand it after the pilot.
5. Measure build and operational isolation before extracting independent services. Rehearse restore,
   monitor delivery failures and verify rollbacks before a production rollout.

## Links

The console manages links at `/w/{workspace}/links`. Any verified workspace member can
create and edit links in that workspace. A short name is globally unique and remains reserved
when archived. Links accept HTTP or HTTPS destinations, an optional UTC expiry, and an
optimistic revision for changes. The list currently displays the newest 200 entries.

Run the independently served public process with `pnpm dev:links`
after applying migrations with the main application. The redirect process calls the shared Links
resolution use case through its PostgreSQL adapter. Set `LINKS_PUBLIC_URL` in the console
to the public origin of that process. In production give it a dedicated host and route `/up`
to its health check. Both processes currently share the same PostgreSQL database and release
workspace. The public process responds with a temporary redirect and increments a total
counter atomically. It records no per-visitor information. Expired and archived links, and
links in archived workspaces, return 404. Removing a workspace deletes its links and releases
their names. Monitor database latency and availability because each visit performs a write.

## Marketing and platform operations

The existing Astro marketing site lives in `apps/marketing`, with English and Spanish
pages and a separately built static output. Run `pnpm --filter marketing build`. Its waitlist
form is disabled by default. To enable it, build with `WAITLIST_ENABLED=true` and set
`WAITLIST_API_BASE` to the canonical API origin, or reverse proxy `/api/` to the Hub on
its origin. The public endpoint accepts the legacy `profile-tailors-launch` form payload,
requires early-access consent and stores the normalized email, language, optional marketing
choice, consent time and version. Duplicate submissions return the same response and do not
alter consent. The rate limiter must use shared storage in a multi-replica deployment.

Grant platform access from the server with `pnpm hub platform:grant-admin` and a verified
account email. This access is independent of workspace ownership. `/platform` shows the most
recent 200 waitlist entries, accounts and operator actions. Administrators can update waitlist
status and delete entries. Status changes do not send mail or issue an invitation. The audit
records these actions and CLI grants, without storing email in the audit row. Account listing
is read-only. Configure real mail and a separate invitation process before contacting anyone.

The imported legal pages, changelog, analytics configuration, sender promises, and claims about
providers and retention describe the previous site. They require review against the actual
operator, infrastructure, product state and privacy practices before publishing or enabling
signup. Waitlist submissions do not contact recipients; configured Newsletter campaigns can send
mail after a workspace operator queues them.

## Margindrop and newsletters

The console links to Margindrop from `/w/{workspace}/feedback`. Set `MARGINDROP_APP_URL`
to the HTTPS URL of the existing back office to expose the link. This is a separate browser
navigation. Margindrop continues to authenticate users, authorize workspace access and serve
its own widgets. The Hub does not infer a workspace mapping, share sessions or access its data.

<!-- coderabbit-ai-generated:v1 -->

<!-- coderabbit-ai-generated-section:v1:ee9d4b8a250e7ee8d7469c7fcf1200b757a55f2a37ccd029c95786c7eff23960 -->

The first newsletter slice is at `/w/{workspace}/newsletters`. Verified workspace members can
create and edit drafts, add subscribers with a statement of consent and record an unsubscribe.
Subscriber and campaign records are scoped to the workspace and deleted with it. An
unsubscribed address remains suppressed and duplicate insertion cannot reactivate it. Members
can page through campaigns and subscribers independently, 50 records at a time, newest first.
Workspace membership grants access to the full subscriber list, so review membership before
adding personal data.

<!-- /coderabbit-ai-generated:v1 -->

Permanent Resend bounces and complaints create a second, Hub-global suppression for the
normalized address because all workspaces use the same Resend account. The Hub marks matching
subscribers as unsubscribed, suppresses their pending deliveries and blocks later campaign
delivery and public confirmation in every workspace. Manual subscriber records use the same
response for suppressed and unsuppressed addresses; a transaction-scoped PostgreSQL advisory lock
serializes signup and webhook writes for the normalized address. Campaign queueing omits globally
suppressed addresses, and workers recheck suppression before delivery. This record has no automatic
expiry
and survives deletion of the source workspace. Campaign and confirmation sends retain an encrypted
recipient correlation keyed by their random `newsletter_delivery` reference outside workspace-owned
rows. A signed event can create suppression only when its reference and normalized recipient match
that record, including after the source workspace and delivery row are purged. The address is not
sent to Inertia props, activity events or logs. There is no application release flow; an operator
must coordinate removal from both the Hub record and the Resend team suppression.

The public subscription page is `/newsletters/subscribe/{workspace}`. It sends a 24-hour
confirmation link through a durable confirmation outbox and the configured mail transport. The
digest, encrypted token and send intent commit together before the transport is called. The
recipient confirms with an explicit POST. Repeated public requests reuse an unexpired pending
credential; an expired or unavailable credential gets a new intent without bypassing confirmation.
A globally suppressed address receives the same public acknowledgement but no confirmation
message; a token issued before suppression cannot reactivate the address. A definite enqueue
rejection marks the intent `failed` without restoring an older digest; only explicit HTTP 429
responses receive bounded retry. An ambiguous result becomes `uncertain` and is not resent. After an
operator releases the global record and provider suppression, a new public request clears only the
matching workspace-level delivery block and still requires explicit confirmation. The campaign
editor validates the trimmed body against the server's 100,000-byte UTF-8 limit and reports errors
on the body field. Each
campaign freezes its draft and snapshots the current subscribers when queued. The scheduler runs
`newsletters:dispatch` every minute, claiming up to 100 deliveries per run. Before each claim,
it checks consent, workspace state and both workspace and global provider suppressions. Claims
already in progress may complete after a later unsubscribe. Ambiguous provider errors and stale
claims become `uncertain` and are never automatically resent. An explicit HTTP 429 returns to
`pending` with `Retry-After` or a 30/60/120/240-second backoff, for at most five total attempts;
exhausted rate limits and definitive rejections become `failed`. The counts in the console show
transport acceptance, not proof of inbox delivery. Confirmation messages follow the same retry
policy: only explicit HTTP 429 responses retry, using `Retry-After` or a 30/60/120/240-second
backoff for at most five total attempts; rejections become `failed`, while ambiguous outcomes and
claims stale for more than five minutes become `uncertain` and are never automatically resent. A
campaign with no subscribers has no deliveries.

Each message includes a subscriber-specific unsubscribe link. Visiting the link displays a
confirmation page and a POST records the unsubscribe. Confirmation and unsubscribe URLs are
credentials. Exclude these paths from proxy and analytics logs. Configure a stable application
key, a canonical HTTPS `APP_URL`, a real `MAIL_MAILER`, sender identity, queue worker and
scheduler before using live mail. The Newsletter adapter rejects the `log` mailer outside the test
environment so message bodies and consent links are not written to application logs. Test with
controlled recipients first. The Resend webhook verifies Svix signatures
and timestamps, deduplicates by `svix-id`, and requires the stored delivery reference and recipient
to match; when a reference and provider message ID resolve to active ledger records, they must
identify the same delivery. Unmatched or conflicting events do not change delivery or suppression
state. Permanent bounces and complaints create global suppression; temporary, transient,
undetermined and unknown bounce types mark only the matching delivery `failed`, with no automatic
retry or global suppression. Signed delivery events can reconcile `uncertain` rows, and a later
event cannot downgrade a stronger outcome. The reconciler stores hashes of examined provider
cursors; a repeated cursor or an empty page that claims more results marks the delivery ambiguous,
not complete, and does not trigger a resend. The campaign summary distinguishes failed and
suppressed deliveries. A delivery receipt updates only its original provider reference; an
expired claim can be reconciled, but a replaced claim or stronger webhook outcome cannot be
overwritten. Reconciliation stores the last provider outcome with its retained correlation; an
outcome that does not advance that record cannot recreate a suppression after an operator release.
The Hub does not provide a suppression-release action.

Newsletter application code defines outbound `Mailer` and inbound `WebhookDecoder` ports in
`src/newsletters/ports.rs`. `src/newsletters/infrastructure/laravel_mail.rs` maps normalized
messages to Laravel Mail; `src/newsletters/infrastructure/resend_webhook.rs` verifies Svix
signatures and maps Resend payloads to internal delivery events. `src/newsletters/webhook.rs`
owns correlation, idempotency, delivery-state precedence and suppression rules. A provider change
replaces the corresponding infrastructure adapter and its configuration or route wiring; it
does not change campaign, consent, suppression or reconciliation rules. A new provider must
support equivalent recipient correlation and authenticated delivery outcomes.

Newsletter activity uses the existing `workspaces.changed.v1` outbox contract so workers from a
previous build can consume events during a rolling deployment. If a mixed-version rollout has
already exhausted retries for `newsletters.changed.v1`, run `newsletters:recover-outbox` to restore
those un-dispatched events to the compatible kind and make them ready for the idempotent activity
consumer.

General provider-specific rate management beyond the explicit HTTP 429 retry policy is not
implemented. Existing waitlist entries are not imported into newsletters and do not imply
newsletter consent.

### Resend reconciliation

When `MAIL_MAILER=resend` and `RESEND_API_KEY` is configured, the scheduler runs
`newsletters:reconcile` every minute; operators can also invoke it directly. The key
must have permission to list and retrieve sent emails. Reconciliation only reads
Resend and never retries a send. Known Resend IDs are retrieved directly. For other
uncertain deliveries, it persists a cursor and any matching ID per delivery, scans
at most one page per delivery per run, and checks both the unique
`newsletter_delivery` tag and recipient. There is no fixed history window: subsequent
runs continue into older pages. A failed page or candidate lookup is retried without
skipping the unexamined message. Up to 100 deliveries are selected per run, ordered by
last check to avoid starvation. The scheduler's overlap lock requires a shared cache
store across scheduler instances; the persisted compare-and-swap also protects progress
from concurrent manual runs. Ensure migrations have run before enabling the task.

A scan is completed before applying a match so duplicate matching messages across
pages leave the delivery uncertain for operator investigation. Missing results are
never treated as evidence that the email was not sent; after reaching the end without
a match the next scan starts over. API errors and unrecognized statuses remain
uncertain. A retrieved bounce has no bounce classification, so it is recorded as an
unknown bounce without global suppression; a later permanent bounce webhook can apply
suppression. The API's last event is a snapshot, not an event history, so a later
engagement event cannot reveal an earlier complaint.

### Newsletter operations

The platform administrator dashboard displays aggregate delivery counts across workspaces,
including stale sending claims (older than five minutes), uncertain and ambiguous deliveries,
failures and suppressions. The oldest uncertain timestamp is the original claim time, not the
moment it became uncertain; older records without a claim time are not included in that age.
No subscriber address or message content is included in this operational summary.

The `newsletters:dispatch` command records its most recent start, successful completion and
failure. These timestamps measure execution of that command, not scheduler health by themselves
or delivery to an inbox. A missing or old start requires checking the scheduler and database;
a recent start without a later completion may indicate an interrupted or still-running job.
A completed dispatch can still contain individual uncertain or failed deliveries. Compare the
values with the one-minute schedule and expected batch size, check application logs, queue and
provider dashboards, and investigate ambiguous matches. Never automatically resend an uncertain
message. Check Resend before any manual replacement. Timestamps are stored in the application
database and are not an independent heartbeat: use external monitoring and alerting for database
or application outages. This dashboard does not configure alerts or perform a restore rehearsal.
