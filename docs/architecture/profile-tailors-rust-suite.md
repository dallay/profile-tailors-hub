# Profile Tailors Hub architecture

See the [system overview](system-overview.md) for C4 views, module boundaries, and route/data/event
contract maps.

## First release

The Hub is a clean rebuild. No production data import, legacy credentials, DNS changes or
changes to Margindrop are required. The former Kotlin project provides product examples.
The Hub uses a Cargo workspace and a pnpm workspace. The root package serves the Vue/Inertia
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

| Existing capability | Decision |
| --- | --- |
| Identity and Keycloak BFF | Use verified Hub accounts and private invitations. Revisit SSO when another console needs it. |
| Workspace navigation | Keep server-authorized membership, roles and the shared sidebar. |
| Social scheduler | Keep the intended production rollout LinkedIn-first; current code also exposes Threads publishing. |
| Media library and ideas | Media controls and post ideas exist in the current Publishing journey; decide separately whether to include them in a specific launch. |
| Astro marketing, waitlist and operator admin | Keep marketing/waitlist deployment separate; waitlist is build-time opt-in, and platform access is a separately granted role, not workspace ownership. |
| Analytics | Defer until real measurements are available. |

## Ownership

The active workspace is a navigation preference. Every publishing request uses the authenticated
account and workspace from the route. Drafts and credentials belong to that membership. The
workspace activity projection receives event names and identifiers only. Removing a membership
deletes its private posts, attempts and connection. Archiving cancels pending delivery and removes
connections. A request already handed off to a provider may complete after disconnect.

The browser renders /w/{workspace}/publishing. It submits JSON with the session CSRF token to
the posts, connect and disconnect subpaths. New posts require a stable request_key per composer.
Updates require the post ID and current revision. A stale write returns 409. Save, schedule,
publish, cancel and delete use the same domain transition rules. UTC epoch seconds are authoritative.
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
The token is encrypted and requires reconnection on expiry. Keep callback query strings out of proxy logs.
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
   Add Newsletters with its own subscribers, consent and suppression rules.
5. Measure build and operational isolation before extracting independent services. Rehearse restore,
   monitor delivery failures and verify rollbacks before a production rollout.

## Links

The console manages links at `/w/{workspace}/links`. Any verified workspace member can
create and edit links in that workspace. A short name is globally unique and remains reserved
when archived. Links accept HTTP or HTTPS destinations, an optional UTC expiry, and an
optimistic revision for changes. The list currently displays the newest 200 entries.

Run the independently served public process with `cargo run -p links-redirect -- serve --port 8001`
after applying migrations with the main application. Set `LINKS_PUBLIC_URL` in the console
to the public origin of that process. In production give it a dedicated host and route `/up`
to its health check. Both processes currently share the same PostgreSQL database and release
workspace. The public process responds with a temporary redirect and increments a total
counter atomically. It records no per-visitor information. Expired and archived links, and
links in archived workspaces, return 404. Removing a workspace deletes its links and releases
their names. Monitor database latency and availability because each visit performs a write.

## Marketing and platform operations

The existing Astro marketing site lives in `apps/web/marketing`, with English and Spanish
pages and a separately built static output. Run `pnpm --filter marketing build`. Its waitlist
form is disabled by default. To enable it, build with `WAITLIST_ENABLED=true` and set
`WAITLIST_API_BASE` to the canonical API origin, or reverse proxy `/api/` to the Hub on
its origin. The public endpoint accepts the legacy `profile-tailors-launch` form payload,
requires early-access consent and stores the normalized email, language, optional marketing
choice, consent time and version. Duplicate submissions return the same response and do not
alter consent. The rate limiter must use shared storage in a multi-replica deployment.

Grant platform access from the server with `cargo run -- platform:grant-admin` and a verified
account email. This access is independent of workspace ownership. `/platform` shows the most
recent 200 waitlist entries, accounts and operator actions. Administrators can update waitlist
status and delete entries. Status changes do not send mail or issue an invitation. The audit
records these actions and CLI grants, without storing email in the audit row. Account listing
is read-only. Configure real mail and a separate invitation process before contacting anyone.

The imported legal pages, changelog, analytics configuration, sender promises, and claims about
providers and retention describe the previous site. They require review against the actual
operator, infrastructure, product state and privacy practices before publishing or enabling
signup. No external recipients are contacted by this implementation.
