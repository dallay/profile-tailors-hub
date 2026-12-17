# Profile Tailors Hub architecture

## First release

The Hub is a clean rebuild. No production data import, legacy credentials, DNS changes or
changes to Margindrop are required. The former Kotlin project provides product examples.
The Hub uses a Cargo workspace and a pnpm workspace. The root package serves the Vue/Inertia
console. A web process, a queue worker and a scheduler run the same Rust build.

| Existing capability | Decision |
| --- | --- |
| Identity and Keycloak BFF | Use verified Hub accounts and private invitations. Revisit SSO when another console needs it. |
| Workspace navigation | Keep server-authorized membership, roles and the shared sidebar. |
| Social scheduler | Rebuild text posts for one personal profile per author and workspace. |
| Media library, ideas, Threads | One JPEG or PNG per post, private image library and separate connections. Live provider validation remains outstanding. |
| Astro marketing, waitlist and operator admin | Preserve the public release boundary. Add separate platform permissions before bringing admin features over. |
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
The outbox projects activity separately. No provider request occurs inside the SQL transaction.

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
2. Add Links with independently served public redirects and private workspace management.
3. Bring over Astro content, consent, waitlist and platform administration.
4. Integrate Margindrop through explicit contracts. Keep existing embeds on their current origin.
   Add Newsletters with its own subscribers, consent and suppression rules.
5. Measure build and operational isolation before extracting independent services. Rehearse restore,
   monitor delivery failures and verify rollbacks before a production rollout.
