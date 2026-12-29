# Newsletter send review and confirmation

- **Status:** Proposed for slice P0-4 of `docs/evidence/newsletter-core-sdd.md`, under decision D3 (approved by the
  maintainer on 2026-12-24, design direction only: members prepare drafts, only a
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

### 2. A confirmation carries the review the owner acknowledged

Checking only the draft's revision isn't enough. Another owner can change the publication's sender
without touching the draft, or readers can subscribe, between the moment the review is shown and the
moment it is confirmed. A confirmation must therefore prove which review the owner saw.

- **The sealed review.** When an owner opens the review, the server adds a `token` to it: the
  application's authenticated encryption (`laravel::crypt`) of what the review showed. That is the
  owner who saw it, the workspace, publication and issue, the revision, the sender (domain, From
  name and address, or none for the platform sender), the audience rule, the recipient count, and
  when it was issued. A caller can neither forge nor alter it, and the server never takes the sender,
  audience or count from the request itself. Members, who can't send, get no token.
- **The acknowledgement.** The page posts the token with `acknowledged: true`, which it sends only
  after the owner ticks the box that names the issue, the sender and the count.
- **What makes a confirmation stale.** A token that is missing, can't be opened, or was issued to
  another user or for another workspace, publication or issue, gets 422 on `review`: this owner
  wasn't shown a review of this issue. So does a missing acknowledgement. A genuine token gets 409,
  and nothing is queued, when:
    - it is older than an hour;
    - the revision no longer matches;
    - the publication's sender no longer equals the one it showed (platform to custom, custom to
      platform, or one custom sender to another);
    - more people would receive the issue than it showed.

  The page then reloads with a fresh review, and the owner must acknowledge it again.
- **The recipient count is an estimate.** The page says so. Fewer recipients at confirmation than at
  review is accepted: people who left or were suppressed in between are not sent to, and the record
  keeps the number actually queued. More is refused, because the owner never saw that audience.
- **No race with a sender change.** Confirming locks the workspace and membership rows (`authorize_owner`), and so does
  changing the sender, so one waits for the other.
- **A token is not reusable.** Once the issue is queued it isn't a draft, so replaying the same
  token gets 409 and queues nothing more.

### 3. Confirming reruns the checks and records a snapshot

The existing `POST …/campaigns/{id}/send` stays the only way to send. It needs an owner, the
revision that was reviewed, and the review from decision 2. Inside its transaction it:

1. Locks the draft row and checks the revision (409 when the draft changed).
2. Checks the sealed review and the acknowledgement (decision 2).
3. Reruns the blockers. A blocker gets 422 with a field error on `review`, so nothing is queued.
4. Inserts the deliveries with the same audience rule as before. If that inserts nothing, the
   transaction is rolled back with the no-recipients error; if it inserts more than the review
   showed, it is rolled back with 409. The count recorded is the one actually inserted.
5. Marks the issue queued and records on it:
    - `confirmed_at` and `confirmed_by`;
    - `confirmed_revision`, the reviewed revision;
    - `audience_rule`, a stable name for the rule above (`publication_subscribed_not_suppressed`);
    - `recipient_count`;
    - `sender_from_name`, `sender_from_email` and `sender_domain_id`, all null when the platform
      sender is used.

The UI never decides any of this. A request that skips the review page has no sealed review and is
refused. The dispatcher still checks every address against suppressions and its subscription just
before its email goes out.

### 4. The dispatcher uses the recorded sender

For a confirmed issue the dispatcher sends from the recorded sender, and still requires its domain
to be verified at the moment of sending: a domain that lost verification fails the delivery, as
today. Issues without `confirmed_at` keep today's behavior and read the live publication sender:
welcome sequence emails, and issues queued before this change.

### Delivery-time authorization (security follow-up)

Claiming a delivery reserves one attempt and captures its consent generation and sender. It is not
permission to contact the provider: a reader may unsubscribe after that claim commits.
The dispatcher takes a second transaction immediately before invoking its mailer. This transaction
revalidates the exact campaign, subscriber, attempt and provider reference, queued campaign and
active workspace/publication, original generation and subscribed status, both suppression scopes,
verified sender snapshot, and active automation/run when applicable. It records a correlation and
refreshes the send lease only when authorized. **The commit of this transaction is the final
pre-I/O authorization boundary.** A revocation committed before it prevents provider invocation.
A revocation after it cannot recall an in-flight message; receipt processing and uncertainty
reconciliation still apply. No database lock is held during the provider call.

The gate acquires the per-address advisory lock without waiting, then locks the exact delivery,
campaign, subscriber and workspace rows using `SKIP LOCKED`; automation runs and sequences are
locked the same way. The address lock serializes suppression and public consent writers; the
subscriber lock serializes other consent mutations, and workspace locks serialize owner-authorized
sender, domain and sequence changes. Nonblocking locks avoid the inversion with an owner who
already holds the workspace before acquiring the address or a sequence worker holding its run.
A fresh read after acquiring the locks checks the actual authorization state. A skipped row is
contention, not a missing or revoked record: the exact claim is checked separately before retry.

The gate tries up to 50 times with 100 ms between attempts (about five seconds of sleeping plus
query latency), and limits relation-level lock waits to 250 ms. A paused valid automation returns
to pending without consuming an attempt. Persistent contention returns the still-owned, known-unsent
claim to pending with a 30-second delay so the dispatcher does not immediately spin on it, without
charging the provider retry budget. A later claim must authorize again. A replaced, finalized or
expired claim is not overwritten. If the delivery row itself remains locked at release, report the
error and never invoke the mailer. The gate never retries provider I/O.
Correlations from previous provider attempts remain intact even if a later claim is refused.

The nullable `pre_io_claim_ref` records an explicit, exact claim that has not crossed final
provider authorization. It is one internal marker on the existing delivery row (deleted with that
row), not a new identity or tenant relationship. The existing unique `provider_ref` index owns
reference uniqueness; no separate foreign key, uniqueness constraint or index is needed for the
marker. A mismatched marker must remain representable during mixed-version rollout, so the exact
match is enforced at recovery and authorization, not by a restrictive migration CHECK.
A new allowed claim sets it to its unique provider reference; the final
gate clears it in the same commit that inserts the correlation and refreshes the 300-second lease.
All known-no-send, terminal and receipt transitions clear the marker. Expired `sending` rows are
processed in batches of at most 100 with `FOR UPDATE SKIP LOCKED` and a fresh exact-claim CAS.
Only a matching non-null marker, positive attempt count and absence of any current correlation,
provider receipt/outcome or reconciliation evidence permit returning to pending: restore the
attempt budget, clear the reference and lease, and delay 30 seconds before a freshly authorized
claim. Losing the row to another claimant invalidates the old in-memory authorization. Otherwise
mark expired claims `uncertain` as before; no already-uncertain claim is automatically replayed.
A gate that commits first refreshed its lease; a crash after the gate remains uncertain even
if the actual transport invocation never started. Absence of a correlation alone proves nothing.

The additive migration has a five-second lock acquisition timeout, introduces no default or
backfill, and leaves historical claims unmarked. The predecessor final-gate binary does not set a matching
marker for its new unique references and may conservatively expire pre-gate claims as uncertain. Deploy
only the new worker version after the migration, draining in-flight old workers and pausing claim
creation during cutover; never run an old sweeper for recovery availability. Roll forward and keep
the additive column. If reverting to the predecessor final-gate binary becomes necessary, its
sweeper is conservative but loses known-unsent recovery; never restore a pre-authorization binary.
Restores must preserve a transaction-consistent database snapshot across delivery and correlation
records; partial restores or manual edits do not establish known-no-send provenance.

### 5. Storage and rollback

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
- The recipient count shown on the review is an estimate. If readers leave in between, the record
  keeps the smaller number actually queued; if readers join, the owner reviews again. The detail page
  shows the recorded count after sending.
- A review left open for more than an hour must be reloaded before sending.
- A send from outside the review page, such as a script posting only the revision, is refused.
- Scheduling (P1-3) will confirm the same way and dispatch later. The snapshot is what it reuses.

## Alternatives considered

- **A separate confirmations table.** An issue is confirmed at most once, because a queued issue
  can't go back to draft, so columns on the issue are enough and keep the dispatcher's single join.
- **Re-reading the sender at dispatch, as today.** That leaves the sender of an issue in flight open
  to change and records nothing, which P0-4 asks for.
- **A client-only confirmation.** Rejected by the SDD: the server must check and record.
- **Storing each review in a table.** It would record every review opened, need cleanup, and need a
  migration. The sealed token proves the same things without new storage, using the application key
  the session cookies already rely on.
- **Posting the sender and count from the page and comparing them.** The caller would supply the
  evidence it is checked against; a forged request could claim any review.
