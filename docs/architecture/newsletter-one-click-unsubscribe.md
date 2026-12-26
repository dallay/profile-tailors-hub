# Newsletter one-click unsubscribe (RFC 8058)

- **Status:** Proposed for slice P0-5 of `docs/evidence/newsletter-core-sdd.md`, under decision D4
  (approved by the maintainer on 2026-12-24, design direction only: RFC 8058 one-click unsubscribe
  through a token-authenticated POST; GET renders a confirmation page and never changes anything).
  This record is reviewed with the pull request that implements it. The maintainer subsequently
  approved consent versioning for the corrective slice after P0-5 merged.
- **Scope:** the unsubscribe link in newsletter issues and the route that handles it. Signup
  confirmation, preference centers, list membership and suppressions are out of scope except for
  the consent generation advanced by a new public signup.

## Context

Every issue already carries an unsubscribe link, built by the dispatcher
(`src/newsletters/delivery.rs`), in the body and in a `List-Unsubscribe` header. The link is
`{APP_URL}/newsletters/unsubscribe/{token}`. The token is the application's authenticated encryption
(`laravel::crypt`) of the workspace, the subscriber and an expiry one year ahead
(`src/newsletters/unsubscribe.rs`). It names no address and can only change its own subscriber.
Tokens from the old Kotlin product are still mapped through `newsletter_legacy_unsubscribe`.

- `GET` renders a confirmation page with an **Unsubscribe** button and changes nothing.
- `POST` unsubscribes the reader. It sits in the `web` route group, so it requires the session's
  CSRF token, and it is throttled at 20 requests a minute per IP address.

RFC 8058 lets a mail app show its own unsubscribe button. The relevant requirements:

- **Section 3.1:**
    - `List-Unsubscribe` "MUST contain one HTTPS URI".
    - `List-Unsubscribe-Post` "MUST contain the single key/value pair `List-Unsubscribe=One-Click`".
    - The POST "MUST NOT include cookies, HTTP authorization, or any other context information".
    - The sender "MUST NOT return an HTTPS redirect".
- **Sections 3.1 and 4:** a valid DKIM signature must cover both headers and list them in its `h=`
  tag.
- **Section 3.2:**
    - The POST "SHOULD be sent as `multipart/form-data`" and "MAY be sent as
      `application/x-www-form-urlencoded`".
    - Its target "is the same as the one in the GET action for a manual unsubscription".

Three things stop the current link from working as a one-click link:

- The issue has no `List-Unsubscribe-Post` header.
- A mail app's POST has no session, so the CSRF check rejects it with 403.
- Mail providers post for many readers from a few shared addresses, so the per-IP limit would
  refuse readers after the twentieth in a minute.

## Decisions

### 1. Headers

The dispatcher adds `List-Unsubscribe-Post: List-Unsubscribe=One-Click` next to
`List-Unsubscribe: <link>`, only when the link is HTTPS. With a plain `http://` `APP_URL`, as in
local development, the issue keeps the human link and makes no one-click claim. `NEWSLETTER_ONE_CLICK_ENABLED=false` also stops advertising one-click in new mail without
changing the endpoint, the body link, or `List-Unsubscribe`. The same headers go
through both mail paths: the global Laravel mailer, and the workspace's own Resend account, where
they are sent in the API request's `headers` field. No `mailto:` address is added.

### 2. One URL, GET confirms and POST changes

The one-click URL is the existing link. A `GET` still only renders the confirmation page, so link
scanners and previews can open it without changing consent. An unexpired delivery link, including a
historical link, can render a purpose-bound manual confirmation for the subscriber's current consent
generation. It has a maximum 15-minute life, cannot outlive the original link, cannot refresh itself,
and is never accepted as a one-click POST. The reader must press the human confirmation button; GET
never suppresses anyone. An invalid, expired or changed confirmation tells the reader to reopen the
original email link or contact the owner. The `POST` route no longer runs
`PreventRequestForgery`. The sealed token in the path is what authorizes the change, as the RFC
expects. A cross-site page can't use it without already holding the token.

- **One-click request:** a body of `List-Unsubscribe=One-Click`, form-encoded or multipart. It
  gets `200` with a short text body, `Cache-Control: no-store` and `Referrer-Policy: no-referrer`,
  and never a redirect. An old generation's request is acknowledged without changing a new consent
  or claiming that the current subscription was stopped.
- **Any other POST,** such as the confirmation page's button: it keeps the existing response, a
  redirect back with a flash message for a successful current-generation request. A stale manual
  token is rejected so omitting or changing the RFC body cannot bypass the generation check.

### 3. Refusals and repeats

- **Refusals:** forged, tampered and expired tokens, and tokens whose subscriber isn't in the
  token's workspace, change nothing and get the same `404`. The response doesn't say which of
  these it was.
- **Repeats:** the subscriber row is locked. A link for a reader who has already unsubscribed
  returns success, keeps the first `unsubscribed_at`, and writes no second
  `subscriber_unsubscribed` outbox event. Before this change every repeat wrote another event.
- **Consent generation:** `newsletter_subscribers.consent_generation` is a non-negative, monotonic
  counter on the subscriber, not a timestamp. A public signup moving an unsubscribed contact to
  pending increments it atomically under the same row lock; confirmation retains it. Deliveries
  stamp the generation from the locked subscriber row. Every POST compares the authenticated grant's
  generation while holding the row lock, before any mutation or outbox event. This also covers a
  signup and old mailbox retry racing in the same second.
- **Compatibility:** UUID grants without a generation and migrated numeric grants still open with
  their original expiry and tenant mapping, as generation zero. Existing records default to zero;
  only pending rows that retain a prior `unsubscribed_at` start at one, because that is evidence of a
  newer opt-in and no delivery is issued while pending. A past already-confirmed re-consent cannot be
  reconstructed reliably from the old row (confirmation cleared the prior marker), so generation zero
  preserves existing valid mailbox links rather than guessing. Once a later cycle starts, old automated
  POSTs never cancel it. A reader can intentionally use the original unexpired link's human GET and
  confirmation to unsubscribe the latest cycle; old mailbox retries cannot do that on their own.

### 4. Rate limit per reader

A route middleware (`throttle_unsubscribe`) keeps 20 requests a minute in the
`newsletter-unsubscribe` bucket, but counts by reader. The reader is the workspace and subscriber
found in the database for the token: a current token's pair must exist, and a legacy token is
resolved through `newsletter_legacy_unsubscribe`, so a migrated reader's old and new links share
one counter, as do a reader's links from different issues. A token that can't be opened, whose
subscriber isn't in the named workspace, or whose legacy ids map to no one is counted against
the caller's address, which still limits guessing. The response for those stays the same `404`. The
lookup is itself limited: the ids sealed in a link are counted, without a query, at 20 a minute
before the reader is looked up, so one link can't cause unlimited database reads. Middleware uses
Laravel's matched, already decoded `token` route parameter rather than parsing the URL as a form;
malformed suffixes cannot spend a valid reader's allowance.

## What is not verified

- **DKIM coverage:** this is a requirement of the sending service, not of this code. Resend signs
  messages for verified domains. Whether its signature lists `List-Unsubscribe` and
  `List-Unsubscribe-Post` in `h=` has not been checked against a real delivered message. The
  global mailer's transport hasn't been checked either. Until a real message from each path is
  inspected, no mail provider's one-click button is claimed to appear.
- **Tests used no real mail:** they use the framework's mail fake and a faked Resend API. No real
  message was sent, and no mailbox was asked to unsubscribe anyone.
- **Bulk-sender rules:** the mailbox providers' rules for bulk senders (one-click support,
  processing time) need the DKIM point above confirmed before compliance is claimed.

## Consequences

- **Behavior change:** the unsubscribe POST no longer checks CSRF. That is the point of the change,
  and the token is still required.
- **Pages:** the human flow is unchanged. The confirmation page is still English only, as before;
  translating it is a separate follow-up.
- **Release cutover:** consent generations only hold if every running process uses them. A web
  process from an earlier release would accept a new signup without advancing the generation, or
  handle an unsubscribe POST without checking it. A dispatcher from an earlier release would send
  links without a generation, which the new endpoint reads as generation zero, so for a reader
  already on a later generation the mail client's one-click POST would be acknowledged without
  unsubscribing them. Neither can be repaired by finishing the rollout: the row or the delivered
  link stays wrong. Follow the coordinated cutover in `docs/architecture/pt-hub-readiness.md`,
  including waiting for **every** active `newsletters:dispatch` command to exit (not just draining
  queued work). Dispatch itself claims deliveries. Never resume earlier-release writers after
  migrating, even if no new one-click headers have been advertised. Pending re-consents with a
  retained unsubscribe marker move to generation one; all other historical rows remain at zero.
  There is no reliable backfill for prior confirmed consent cycles.
- **Rollback:** this correction adds a forward-compatible generation column. Do not remove the
  column or revert the endpoint after issuing versioned or RFC 8058 links. If advertising one-click
  must stop, set `NEWSLETTER_ONE_CLICK_ENABLED=false` and restart the configured mail dispatchers
  through the normal deployment process. The same HTTPS URL, token authentication, CSRF-exempt POST,
  scope/rate limits, non-mutating GET and legacy mapping remain supported for outstanding grants
  through their original expiry (up to one year after the last advertised delivery). A full rollback
  is not an allowed routine rollback once the migration has run. Before migration, confirm that
  no such links were issued; do not infer that from synthetic test runs. If a
  defect affects the handler, roll forward with a compatible repair rather than stranding old mail.
