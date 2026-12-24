# Newsletter send review and confirmation

- **Status:** Proposed for slice P0-4 of `docs/evidence/newsletter-core-sdd.md`, under decision D3
  (approved by the maintainer on 2026-12-24, design direction only: members prepare drafts, only a
  workspace owner sends). This record is reviewed with the pull request that implements it.
- **Scope:** sending a newsletter issue to its publication's subscribers. Welcome sequence emails,
  scheduling (P1-3), audience segments (P1-5) and one-click unsubscribe (P0-5) are out of scope.

## Context

Today an owner presses **Send** in the issue list and confirms a browser dialog. The server then,
in one transaction, checks the owner role and the draft revision (a stale revision gets 409),
marks the issue queued and inserts one delivery row per subscribed, not globally suppressed
subscriber of the publication. The dispatcher later rechecks consent and suppression for each row
before calling the mailer.

Two things are missing:

- **Nothing is shown before sending.** The owner doesn't see how many people will receive the
  issue, which sender it goes out from, or that something will make every delivery fail (an
  unverified sender domain) or deliver nothing (no subscribers). An issue with no recipients is
  marked queued anyway.
- **The sender is not recorded.** The dispatcher reads the publication's sender setting when each
  email goes out, so changing that setting while an issue is being delivered changes the sender
  for the remaining emails. Nothing records who confirmed the send, or what they confirmed.

## Decisions

### 1. A server preflight, shown on a review page

`GET /w/{workspace}/newsletters/campaigns/{id}/review` renders a review of a draft, computed by the
server from the saved draft:

- **Blockers:**
    - no recipients;
    - a publication sender whose domain is not verified.
- **Recommendations:**
    - the issue uses the platform's default sender, because the publication has none;
    - the message is close to the 100 KB size limit, which some mail apps clip.
- **Summary:** the recipient count, the sender, the revision, and the content preview the
  detail page already shows.

Each check has a stable code and the step that fixes it (content, audience or sender). The page
links to that step and translates the text. The review is read-only: members can open it, and only
owners see the send control. Issues that are not drafts have no review; the URL answers 404.

Every email already carries an unsubscribe link and a `List-Unsubscribe` header, added by the
dispatcher. The review states this as a fact, not as a check that could fail.

### 2. Confirming reruns the checks and records a snapshot

The existing `POST …/campaigns/{id}/send` stays the only way to send and keeps its contract: an
owner, the revision that was reviewed, and 409 when the draft changed. Inside its transaction it now:

1. Locks the draft row and checks the revision.
2. Reruns the blockers. A blocker gets 422 with a field error on `review`, so nothing is queued.
3. Inserts the deliveries with the same audience rule as before. If that inserts nothing, the
   transaction is rolled back with the no-recipients error: the count is the one actually inserted,
   not an earlier estimate.
4. Marks the issue queued and records on it:
   - `confirmed_at` and `confirmed_by`;
   - `confirmed_revision`, the reviewed revision;
   - `audience_rule`, a stable name for the rule above (`publication_subscribed_not_suppressed`);
   - `recipient_count`;
   - `sender_from_name`, `sender_from_email` and `sender_domain_id`, all null when the platform
     sender is used.

The UI never decides any of this. The review page is a convenience, and a request that skips it
gets the same checks.

### 3. The dispatcher uses the recorded sender

For a confirmed issue the dispatcher sends from the recorded sender, and still requires its domain
to be verified at the moment of sending: a domain that lost verification fails the delivery, as
today. Issues without `confirmed_at` keep today's behavior and read the live publication sender:
welcome sequence emails, and issues queued before this change.

### 4. Storage and rollback

The new columns sit on `newsletter_campaigns`, with a check that a confirmed row has its
confirmation fields. `confirmed_by` references `users(id)` with `ON DELETE SET NULL`, so deleting a
user doesn't block on, or delete, the issues they sent. `sender_domain_id` has no foreign key, so a
domain can still be removed; the dispatcher then finds no verified domain and fails the delivery
rather than falling back to another sender. No existing row is changed.

The rollback in `database/rollbacks/newsletter_send_confirmation.sql` drops the columns only while
no issue has been confirmed. Once one has, it refuses and asks to roll forward, because dropping the
record of who sent what, and from which sender, would lose information.

## Consequences

- Sending takes one more page: Send in the list opens the review, which replaces the browser dialog.
- An issue with no recipients can no longer be queued. Tests that queued empty issues add a
  subscriber.
- The recipient count shown on the review can differ from the recorded one if subscribers change in
  between. The detail page shows the recorded count after sending.
- Scheduling (P1-3) will confirm the same way and dispatch later. The snapshot is what it reuses.

## Alternatives considered

- **A separate confirmations table.** An issue is confirmed at most once, because a queued issue
  can't go back to draft, so columns on the issue are enough and keep the dispatcher's single join.
- **Re-reading the sender at dispatch, as today.** That leaves the sender of an issue in flight open
  to change and records nothing, which P0-4 asks for.
- **A client-only confirmation.** Rejected by the SDD: the server must check and record.
