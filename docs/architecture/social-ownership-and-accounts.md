# Social ownership, channel accounts and authorization

**Status:** Accepted on 2026-12-23 by Yuniel Acosta, with the two decisions recorded under *Decisions on the open
questions*. Each step of the migration contract lands in its own pull
request, only after the previous step is reviewed and merged. **Scope:** the Social bounded context (posts,
publications, ideas, media used by posts, channel
connections, posting schedules, and later engagement and metrics).

## Context

Today every Social row is private to its author inside a workspace:

- `posts`, `media_files`, `social_connections` and `social_posting_schedules` are keyed by
  `(workspace_id, user_id)` and reference `workspace_memberships(workspace_id, user_id)` with
  `ON DELETE CASCADE`. Removing a member deletes that member's posts, media, connections and
  schedules.
- `Author::check` locks the workspace and the caller's membership and answers 404 when either is
  missing or the workspace is archived. Every query then filters by the caller's `user_id`, so a
  second member of the same workspace cannot see or touch the first member's rows (404).
- A channel is a network enum (`linkedin`, `threads`) plus one connection row per author. The
  OAuth credential is stored encrypted in `social_connections.credential` and is decrypted only
  by the delivery adapter.
- Workspaces have two roles, `owner` and `member` (`workspaces::domain::Role`). Personal
  workspaces (`personal_user_id`) have one member and accept no invitations.
- Archiving a workspace cancels queued and scheduled publications and deletes its connections.
- The worker claims a due publication under `FOR UPDATE OF w, m, p, d`, saves the claim, and calls
  the provider outside the transaction. An unclear provider answer becomes `uncertain` and is never
  replayed (`domain::transition`).

## Decision

1. **New Social content and channel accounts are owned by the workspace.** Authorization uses the
   existing workspace roles; Social introduces no role table of its own. A personal workspace stays
   private because it has one member.
2. **Legacy rows keep their current visibility.** Every row that exists when the change ships stays
   visible only to its author until someone authorized moves it (see *Transfer*). Members invited
   before or after the change never gain access to legacy private posts, media or connections by
   migration alone.
3. **Attribution is separate from ownership.** Rows keep `created_by` (the author) and gain
   `updated_by`; neither grants access.
4. **A channel account is an entity**, not a network enum: provider, provider account id, display
   name, avatar URL, granted scopes, health, connected by, connected at. Sharing an account shares
   the *capability to schedule or publish through it* according to role; it never exposes the
   token and never widens the OAuth scopes the provider granted.
5. **Members may schedule or publish through a shared account only when its owner enables
   `members_can_publish` on that account.** The default is off.
6. **Delivery is recorded per destination** (post intent → one delivery per account), so success,
   failure and `uncertain` are independent per account. Multichannel work depends on accounts.
7. **Private rows stay author-only, owners included.** Nothing moves to the workspace on its own:
   transfer needs the author's explicit consent and, when the author is a member, the workspace
   owner's approval. No step widens the OAuth scopes a provider granted.

## Entities

| Concept                      | Meaning                                                   | Grants access?              |
|------------------------------|-----------------------------------------------------------|-----------------------------|
| Shared workspace entity      | `visibility = 'workspace'`; any member may read it        | Yes, per the matrix         |
| Private legacy entity        | `visibility = 'private'`; only `created_by` may read it   | Only to its author          |
| Author / editor identity     | `created_by`, `updated_by`; audit and display only        | No                          |
| Account destination identity | `social_accounts` row: provider + provider account id     | Via role and account switch |
| Delivery status              | one row per (post, account): state, external id, attempts | No; follows the post        |

## Authorization matrix

Deny by default. A route or job that is not listed is denied. An ID outside the caller's
workspace, or a private row of another author, answers **404**, never 403, so IDs cannot be
enumerated. A visible row the caller may not change answers **403**.

| Action                                                                    | Owner                                 | Member                                       | Author of private legacy row         | Other workspace   |
| ------------------------------------------------------------------------- | ------------------------------------- | -------------------------------------------- | ------------------------------------ | ----------------- |
| View shared drafts, ideas, queue, calendar                                | ✓                                     | ✓                                            | —                                    | 404               |
| Create or edit a shared draft or idea                                     | ✓                                     | ✓                                            | —                                    | 404               |
| Delete a shared draft or idea                                             | ✓ any                                 | own only (403 otherwise)                     | —                                    | 404               |
| View or edit a private legacy row                                         | only if author                        | only if author                               | ✓                                    | 404               |
| Schedule, queue or publish through an account                             | ✓                                     | only if `members_can_publish`                | through own legacy connection only   | 404               |
| Cancel a scheduled shared post                                            | ✓                                     | own, if allowed to publish                   | own                                  | 404               |
| Resolve an `uncertain` delivery (never resends)                           | ✓                                     | 403                                          | own legacy only                      | 404               |
| Connect, reconnect or disconnect a workspace account; change its scopes   | ✓                                     | 403                                          | —                                    | 404               |
| Connect, reconnect or disconnect one's own private account                | ✓                                     | ✓                                            | ✓                                    | 404               |
| Share one's own private account with the workspace                        | connector consents                    | connector consents, then an owner approves   | only the connector                   | 404               |
| Toggle `members_can_publish`                                              | ✓                                     | 403                                          | —                                    | 404               |
| Edit the posting schedule of a shared account                             | ✓                                     | 403                                          | own legacy                           | 404               |
| Transfer private rows to the workspace                                    | author consents; no approval needed   | author consents, then an owner approves      | only the author can consent          | 404               |
| Invite, remove members, change roles                                      | ✓ (existing workspace rules)          | 403                                          | —                                    | 404               |
| Read media used by a shared post                                          | ✓                                     | ✓                                            | own private                          | 404               |
| Read analytics of a shared account                                        | ✓                                     | ✓                                            | own legacy                           | 404               |

The person who connected an account may always disconnect it, even after losing the owner role,
because the credential is their identity. A member's own account stays private to them until they
share it, the same consent-and-approval rule as moving private content (amended 2026-12-24).

Every check runs on the server: HTTP handlers, the worker at claim time, media download, and
analytics queries. Hidden buttons are a convenience, not a control.

## Migration contract

The change is additive and reversible in this order. Each step is its own pull request.

1. **Authorization module, no schema.** One `publishing::access::authorize(actor, action, resource)`
   (the Social bounded context lives in the `publishing` module) used by every handler and the
   worker; behaviour unchanged because every row is still private.
2. **Columns.** Add `visibility TEXT NOT NULL DEFAULT 'private' CHECK (visibility IN ('private',
   'workspace'))`, `created_by` (backfilled from `user_id`) and `updated_by` to posts, media files,
   connections and schedules. Backfill sets `visibility = 'private'` for every existing row, so
   nothing changes for readers. Each table also gains a workspace foreign key. A shared row must
   not be deleted with its author's membership; that change lands in step 3, together with the
   first shared row, because no shared row can exist before then and changing the membership
   cascade earlier would change what removing a member does today. An insert shim fills
   `created_by` from `user_id`, so reverting the code alone stays safe. Rollback, only before
   step 3: revert the code, then run `apps/hub/database/rollbacks/social_visibility.sql`. It is
   atomic and refuses when any row is shared or a later migration is recorded. It drops the
   columns and deletes only this migration's ledger row, so redeploying applies the step again.
   From step 3 on, roll forward instead.
3. **Reads.** Queries filter `visibility = 'workspace' OR created_by = actor`. New rows default to
   `workspace` in team workspaces; personal workspaces behave the same either way. Rollback:
   restore author-only filters; shared rows become private to their creator again. *As built (2026-12-24):*
    - New posts, ideas and images are inserted as `workspace`. The column default stays `private`,
      so redeploying older code still writes private rows.
    - Until accounts exist (step 5), a post is sent only by its author, through the author's own
      legacy connection. Any other member who tries to schedule, queue or publish it gets 403.
      Superseded in step 5b: a teammate's shared post may go out through a shared account.
    - Saving over a scheduled post takes it off the queue, so it also needs the right to cancel it.
    - A post may attach only an image with the same visibility (422 otherwise). Everyone who reads
      a shared post can read its image, and a private post never shows a shared image as in use.
    - Connections and posting schedules stay private until step 5.
    - Posts and images no longer cascade with the membership. The `social_member_removed` trigger
      on `workspace_memberships` deletes the leaving member's private posts and images and cancels
      their pending deliveries (`author_left`). It does this in the removal's own transaction.
    - A delivery already being sent finishes. If the provider throttles it, the worker re-checks the
      author's membership, under the same locks, before putting it back on the schedule.
      Otherwise it cancels it (`author_left`, or `access_revoked` in an archived workspace).
    - Deleting a *user account* still deletes every row they created (`created_by … ON DELETE
     CASCADE`). Their images are detached from other members' posts, which keep their text.
      Keeping shared rows past account deletion is a separate decision.
    - Deploy the worker with the web code. An older worker cannot read another member's shared
      image, so it would fail a post that uses one.
4. **Transfer.** `POST …/social/transfer` with `dry_run=true` returns counts per kind (posts, ideas,
   media, connections, schedules) and blockers (for example a private media file attached to a
   post being shared). Applying writes one audit row per moved row (`social_transfers`: who, when,
   what, previous visibility). Rollback restores `private` for rows unchanged since the transfer and
   reports rows edited since, instead of silently reverting them. *As built (2026-12-25):*
    - Routes: `GET`/`POST /w/{workspace}/publishing/transfers`, `POST …/transfers/{id}` (approve
      or reject) and `POST …/transfers/{id}/undo`. Each `POST` that changes something has a
      `dry_run` form or is an owner's decision.
    - The author picks posts, ideas and images. Connections and schedules are counted but move
      with channel accounts in step 5, because until then a post is sent only through its
      author's own connection.
    - Blockers: a post moving without its private image (`posts_need_images`), an image moving
      while a private post still uses it (`images_used_elsewhere`), and `nothing_to_share`.
      Either of the first two would pair a shared row with a private one.
    - A member's request waits (`pending`) with its dry run frozen, one per author. Owners see
      its counts, never the rows. Approving re-runs the dry run and refuses (409) if something
      now blocks it. An owner's own request applies at once. Removing a member cancels their
      waiting request.
    - Undo is an owner action. A post goes back to private when its revision and visibility are
      what the transfer left, and its image goes back too. An image goes back when only such
      posts use it. Everything else stays shared and is recorded as `changed` or `missing`, per
      audit row. Undo is refused (`author_left`) once the author has left, because restored rows
      would be private to nobody.
5. **Accounts.** `social_accounts` keyed by `(workspace_id, provider, provider_account_id)` with
   `connected_by`, scopes, health and `members_can_publish = false`. Each legacy connection becomes
   a private account owned by its author. Publications gain `account_id`. The old
   `(workspace_id, user_id, network)` key stays readable for one release.

   As built in step 5a (2026-12-24), with no change in what anyone can see or do:
    - `social_accounts` holds the provider identity, `driver` and `delivery_target`, the encrypted
      credential and its expiry, `health`, `visibility`, `members_can_publish` (false),
      `connected_by`, `connected_at` and who last changed it. `display_name`, `avatar_url` and
      `scopes` are what the provider reported, and NULL when it reported nothing: LinkedIn reports
      them in the exchange it already makes; Threads reports none there. Migrated rows have no
      `connected_at`, because the legacy table never recorded one.
    - Two unique keys: `(workspace_id, provider, provider_account_id)` for shared accounts, and
      `(workspace_id, connected_by, provider)` for private ones, because two members may each hold a
      private connection to the same provider identity.
    - `health` is `connected` or `needs_reconnect`. A delivery that finds its credential refused marks
      the account, but only while it still holds that credential; a reconnect clears it. Expiry is
      read from `expires_at`, never stored as a health value.
    - For one release, triggers mirror private accounts and `social_connections` both ways, writing
      only what differs, so code from before step 5a stays consistent with the same database and a
      disconnect in either table leaves no usable credential in the other. The release after 5b
      drops `social_connections` and both triggers.
    - Accounts reference the membership of their connector, so removing a member deletes their
      accounts; archiving a workspace deletes them too.

   As built in step 5b (2026-12-24):
    - Whoever schedules, queues or publishes a post is its publisher (`publications.scheduled_by`),
      and the post goes out through one account (`publications.account_id`). A request may name the
      account; without one it uses the caller's own private account for the network.
    - A private account carries only what its connector wrote: nobody, owners included, sends a
      teammate's post through their own profile (decided 2026-12-24). A teammate's shared post goes
      out through a shared account, which owners always may use and members may use while
      `members_can_publish` is on. A private post is only ever sent by its author.
    - An owner may share their own private account; members ask an owner (step 5b-2). Sharing
      moves the account's posting schedule along and removes its legacy connection, so older code
      never sends through a shared account. A private account keeps the legacy schedule, whose key is
      the private-account key.
    - Only owners change a shared account's schedule and switch, and disconnect it; its connector
      may always disconnect it. A member cancels their own scheduled post only while they may still
      publish through its account.
    - Queue slots are those of the account, whoever wrote the posts that hold them.
    - The worker locks the workspace and the publisher's membership, then the account, then the
      post. If the publisher may no longer send the post through that account, the delivery fails
      with `access_revoked` and no provider is called. The same check runs before every later
      provider step and before a throttled request goes back on the schedule.
    - Removing a member also cancels what they scheduled and what was waiting to go out through the
      accounts they connected.

   As built in step 5b-2 (2026-12-25):
    - Only the connector consents to sharing an account, owners included: nobody shares another
      member's account. `POST …/accounts/{account}/shares` shares an owner's own account at once (`status: shared`). A
      member's call opens a request in `social_account_share_requests`
      (`status: pending`); asking again while it waits returns the same request.
    - An owner approves or rejects it with `POST …/publishing/account-shares/{request}`
      (`approve`). Approval locks the request and then the account, and checks that the account is
      still the requester's private account. It then shares it exactly as an owner's share does:
      the schedule moves with it, the legacy connection goes away, and `members_can_publish` stays
      off. If the workspace already shares the same provider identity, approval answers 409 and the
      request keeps waiting.
    - The requester may withdraw a waiting request (`POST …/account-shares/{request}/delete`).
      `GET …/publishing/account-shares` lists every request to owners and their own to a member.
      Anyone else gets 404, and a list never carries a credential.
    - A disconnect, the member's removal or an archived workspace deletes the account. A trigger
      on that delete cancels any request still waiting for it. The request row keeps who asked, who
      decided and when, also after its account is gone.
    - Step 5b-2 is a complete user-facing slice. In Social → Preferences, a "Channel accounts" card
      lists the reader's own accounts, with a button to share (owners) or to ask an owner (members)
      while the server says they may (`canShare`), and a button to withdraw a waiting request.
      Owners see members' requests and approve, after a confirmation, or reject them. Members see
      how each of their requests ended. A conflict, such as a request withdrawn while an owner
      decides, says so and reloads the list. The card is in English and Spanish, in both themes,
      and works on mobile and from the keyboard. The page gets the same list as the
      `accountShares` prop, and the accounts carry no credential.
    - Left for step 5c: the switch for `members_can_publish`, editing a shared account's schedule,
      disconnecting a shared account and reconnecting a workspace account from settings, and
      choosing the account in the composer.

   As built in step 5c, first slice (2026-12-25): the `members_can_publish` switch.
    - The "Channel accounts" card lists the workspace's shared accounts. On each one, an owner sees a
      switch, "Members can publish through …", which is off by default. A member sees the rule as a
      read-only badge.
    - The switch sends the value it shows (`POST …/accounts/{account}` with `members_can_publish`),
      not a toggle. A page left open while another owner changed it can therefore never flip the
      setting the wrong way. The page reloads the accounts after every change.
    - The server still decides everything. Members get 403 and other workspaces get 404 on the
      route, and a private account has no switch (422). With the switch off, a member's request to
      schedule, queue or publish through the account answers 403. What they already scheduled
      fails at the worker's claim with `access_revoked`, and no provider is called. The claim locks
      the workspace first, so turning the switch off while workers race for a post lets it out at
      most once, and only if a claim came first.
    - Still left for step 5c: editing a shared account's schedule, disconnecting and reconnecting
      workspace accounts from settings, and choosing the account in the composer.
   As built in step 5c, second slice (2026-12-30): shared accounts as channels, stopping sharing,
   and fresh profiles.
    - **A channel posts through a default account.** When a request names no account, the post goes
      out through the reader's own private account for the network, else through the oldest shared
      account they may publish through (owners always, members while `members_can_publish` is on).
      Sharing an account therefore no longer disconnects its connector's channel. The page tells the
      reader which account that is (`channels.<network>.account`, `accounts[].posting`), the composer
      sends it explicitly, and a scheduled post keeps the account it was scheduled through
      (`posts[].account_id`). The posting schedule shown in Preferences is that account's;
      `scheduleEditable` is false for a member looking at a shared account's.
    - **Stopping sharing** (`POST …/accounts/{account}/shares/delete`) is allowed to the same people
      who may disconnect a shared account: its connector, and owners. The account always goes back
      to its connector, never to the owner who asked: the credential is the connector's identity.
      In one transaction, after the workspace lock and with the account `FOR UPDATE` (the worker's
      order), it cancels the queued and scheduled posts that someone else wrote or scheduled through
      it, because a personal profile carries only what its connector wrote; the connector's own keep
      their time. Its posting schedule moves back to the connector, replacing any they kept for the
      network, and `members_can_publish` resets to off. A claim that came first still goes out once;
      an uncertain delivery is never replayed. If the connector has connected another private
      account for the network since, the answer is 409 until they disconnect one: a member has one
      private account per network. A private account answers 422, another workspace 404, and a
      member who did not connect it 403.
    - **Profiles stay current without pages calling a provider.** `profile_checked_at` records the
      last read of an account's name and picture. `publishing:refresh-profiles` runs hourly without
      overlapping and claims at most 25 connected accounts read more than 7 days ago, oldest first,
      stamping them as it claims them (`FOR UPDATE SKIP LOCKED`), so overlapping runs never ask twice
      and a failing provider waits for the next turn. A provider that no longer accepts the
      credential marks the account `needs_reconnect`; a reconnect since the claim wins over the
      refresh. A picture that fails to load in the browser reports it once per tab
      (`POST …/accounts/{account}/profile`, throttled), which makes the account due now unless it
      was read in the last day. That is at most one provider call per account per day, and about
      one per week in steady state. The migration only adds a nullable column and a partial index,
      which the previous release ignores, so rolling the code back needs no schema change.

6. **Per-account deliveries.** Only after accounts exist.

Removing a member keeps today's rule for their private rows (deleted with the membership) and keeps
their shared drafts, re-attributed for display only. Accounts the member connected are disconnected
and their pending deliveries cancelled, because the credential leaves with the person.

## Bounded post reads (2026-12-27)

A corrective step from the database audit. It adds no ownership rule.

Before this change, the Social page loaded every post of a workspace channel into its props.
Lists, tab counts, insights, the queue's free slot and the calendar were all filtered from that
array in the browser. The page now reads one bounded window per request:

- **Lists:** a keyset page of 50, newest first, after an opaque cursor.
    - "All posts" and "Ideas" page by post id.
    - Drafts, Sent and Needs attention page through the delivery state.
    - Needs attention merges one index range per state.
- **Queue:** pending posts, earliest first, after a `(due_at, id)` cursor.
- **Calendar:** the dated posts of the visible days. The browser computes the days' local
  midnights, so a daylight saving day keeps all of its hours.
    - The server ranks posts within each local day: a month cell gets three, a week column 50.
    - The page also gets each day's exact total and the number of undated drafts.
- **Counts:** one grouped query over the reader's visible rows of the channel. This is O(n) in
  that workspace channel and never touches other tenants. A maintained counter was rejected,
  because every delivery update would contend on one hot row per workspace.
- **Held slots:** the allocator's own query, read only at the schedule's candidate instants in
  the 14-day queue horizon. It returns one row per slot with the number of pending posts on it,
  so the page carries at most the schedule's slot count. The post is named only when it holds the
  slot alone and the reader may see it: that is the only case where editing it frees the slot, so
  a slot two posts share stays held.
- **Pages:** a page names one cursor, `after` or `before`. Each page query has a mirror that reads
  the page before a cursor from the same index backwards, so a URL stays the same length however
  deep the reader goes. A reload, a shared link and the back button show the same page. Stepping
  back to the start shows the true first page. The pager shows how many posts the list holds, not
  a page number, which would cost a count of every row before the cursor.

`publications` gains `workspace_id` and `network`, immutable copies of its post's columns. They are
guarded by a composite foreign key to `posts(workspace_id, network, id)` and filled by an insert
trigger, so a previous release keeps writing deliveries during a rollback. Without them, a page of
one tenant's queue or attention list sorted or skipped every tenant's rows in that state. Partial
indexes serve the pending, dated and ideas reads.

Every page query starts from one workspace's index range, then looks up its partner row by primary
key. `OFFSET 0` fences stop the planner from replacing that with a merge join over a whole primary
key.

Two constraints keep these reads honest:

- **Account tenant:** a publication may name only an account of its own workspace and network,
  through `(workspace_id, network, account_id)`. Disconnecting still clears only `account_id`.
- **Pending time:** a pending delivery always has `due_at`, so the queue's `(due_at, id)` cursor
  orders every row.

The page's statements run in one `READ COMMITTED` transaction. Each one sees committed data, but
the counts and the page may straddle a post that is written between them. The pager therefore
trusts the cursor, not the count, to decide whether another page exists. Running every read at
`REPEATABLE READ` was rejected: the authorization locks would then fail with serialization errors
whenever a membership changes during a read.

A rehearsal on PostgreSQL 19 with 322k synthetic publications compared this with a simpler design
that joins through `posts` and indexes only that table:

- **Lists:** a drafts request costs 16k buffers here against 146k.
- **Calendar and counts:** the simpler design is cheaper (152k buffers against 207k for a month
  request) because its hash join scans every tenant's posts. That cost grows with other
  workspaces, while these reads grow only with the window and the reader's channel.

## Live delivery safety and revocation

The worker re-checks authorization when it claims a delivery, inside the same transaction that locks
workspace, membership, post, publication and account:

- **Revoked before the claim:** the claim fails the check; nothing is sent; the delivery becomes
  `failed` with a permission error.
- **Revoked while the claim is being taken:** the revocation waits on the same row locks, so the
  claim either completes first or sees the revocation.
- **Revoked after the claim:** the request already in flight cannot be recalled. A clear provider
  answer is recorded as returned. An unclear answer becomes `uncertain` and is never retried
  automatically. Any retry, re-dispatch or second step (for example the post after an image upload)
  goes through a fresh claim with a fresh check, so stale permissions never start another external
  request.

Required tests (all with the simulated driver):

1. Revoke membership, then run the worker: no provider call, delivery `failed`.
2. Turn off `members_can_publish`, then run the worker for a member's post: no provider call.
3. Disconnect the account while a claim holds the lock: the disconnect waits; afterwards no
   second request starts.
4. Revoke after the claim with an unclear simulated answer: `uncertain`, attempts = 1, never
   retried.
5. Image upload succeeds, permission revoked, post step: no second provider call.
6. Two workers race on the same delivery during a revocation: at most one claim, at most one call.

## Acceptance tests for roles

With workspace W (owner O, member M) and a user X in workspace V:

1. O and M both see a shared draft created by M; X gets 404 on its ID.
2. M's legacy private draft is invisible to O (404) and to X (404).
3. M cannot schedule through a shared account until O enables `members_can_publish` (403), then can.
4. M cannot connect, reconnect or disconnect a shared account, or toggle the switch (403).
5. M cannot resolve an `uncertain` delivery (403); O resolving it writes an audit row and sends
   nothing.
6. Transfer dry run reports correct counts and blockers; apply makes rows visible to O; rollback
   restores privacy except for edited rows, which it reports.
7. Removing M deletes M's private rows, keeps M's shared drafts and disconnects accounts M
   connected.
8. X gets 404 on every W post, idea, media file, account, schedule, transfer and analytics ID,
   through HTTP and through the worker with a tampered ID.
9. A user who accepts an invitation to W after the migration sees no legacy rows.
10. A personal workspace behaves exactly as before.

## Consequences

- Ideas can be built on the visibility columns (steps 2–3) without a second tenancy migration.
- Multichannel composer and engagement features wait for accounts (step 5).
- Queue slot occupancy, today scoped to `(workspace, author, network)`, moves to `(account)` in
  step 5.

## Decisions on the open questions

Both were accepted as proposed on 2026-12-23:

- **Deleting shared drafts and ideas:** a member may delete only the shared drafts and ideas they
  created; an owner may delete any shared draft or idea. A member deleting someone else's answers
  403, because the row is visible to them.
- **Transfer approval:** moving existing private content to the workspace needs the author's
  explicit consent. When the author is a member, an owner must also approve. An owner can never
  move another author's private rows, and nothing is moved automatically.
