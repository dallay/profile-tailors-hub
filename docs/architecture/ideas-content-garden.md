# Ideas: the content garden

**Status:** Phases 1–3 (the board, templates and feeds) are implemented. The idea-to-post hand-off
remains planned.
**Scope:** the Ideas bounded context: the idea board (groups, tags, images), templates, feeds,
and the hand-off from an idea to a Social post.

## Context

Until now an idea was a Social post with `posts.idea = true`, listed at
`/w/{workspace}/publishing?view=ideas`. It could hold a body and images and nothing else: no
title, no grouping, no tags, no order. Ideas are meant to become the place where content is
thought up before it is written, for Social today and for newsletters later, and to grow features
of their own: news feeds, templates, following other creators. Keeping them as a flag on posts
would tie every one of those features to the publishing tables.

## Decision

Ideas become their own module, with their own tables, routes, page and rail entry
(`/w/{workspace}/ideas`).

- **Tables.** `ideas`, `idea_groups`, `idea_tags`, `idea_tag_links` and `idea_media`, all keyed by
  workspace, with composite foreign keys so a row can only reference rows of its own workspace.
  `idea_media` references the shared media library (`media_files`).
- **Ownership.** The rules of `docs/architecture/social-ownership-and-accounts.md` apply
  unchanged: an idea is shared with its workspace or private to its author; another author's
  private idea answers 404, owners included; members edit shared ideas and delete only their own;
  owners delete any. New ideas are the workspace's unless their author marks them private. Making
  a private idea shared later goes through the existing transfer flow, which now moves `ideas`
  rows and audits them as `entity = 'idea'`. A member who leaves takes their private ideas.
  `src/ideas/access.rs` holds the decision, with its own exhaustive `Action` enum.
- **Groups and tags** belong to the workspace: any member adds one and renames a group; whoever
  added it or an owner deletes it. Renaming a tag is left for later; until then a tag is deleted
  and added again. Unassigned is not a row but every idea without a group. Every workspace
  starts with To do, In progress and Done, stored without a name (`preset`) so the page shows them
  in the reader's language until someone renames them.
- **Views.** The page offers Board and Gallery layouts. The tag filter keeps ideas that have every
  selected tag, and cards cannot be dragged while a filter is active.
- **Order.** Ideas carry a `position` with gaps of 1024; a move writes one row, and the column is
  renumbered in the same transaction when two neighbours leave no room. Moving keeps the idea's
  revision: it does not change what the idea says.
- **Locking.** Every idea write takes the workspace and membership rows `FOR UPDATE`, the lock
  Social's writes and transfers take first, so a transfer never interleaves with an edit of the
  ideas it moves.
- **Images.** An idea's images follow the post rule: the reader must be able to read each one,
  and image and idea are seen by the same people. An image an idea uses cannot be deleted, and
  merging duplicate images moves idea references too.
- **Social integration** goes through URLs and backend functions only; neither frontend feature
  imports the other. The composer's "Save idea" posts to `/w/{workspace}/ideas`. Old links to
  `/publishing?view=ideas` redirect to the board.

### Migration

`2027_01_03_000000_ideas` copies every idea post into `ideas` under the same id (body, visibility,
author, revision, request key), copies its images, rewrites its transfer audit rows to
`entity = 'idea'` so an undo still finds it, and deletes the source posts. Covered by
`tests/ideas_migration.rs`.

**Rollout needs a coordinated cutover.** The previous release does not know `idea_media` or idea
transfer audits: it would let an image an idea uses be deleted, and it would mark a transfer that
moved ideas as undone without restoring them. So no previous-release web or worker process may run
once the migration has: stop them, run the migration, then start only this release. `posts.idea`
and `posts_tenant_ideas` stay in the schema until a later migration drops them; no code writes
them, and after the cutover no row has `idea = true`.

### Templates (phase 2)

`idea_templates` holds reusable starting points at `/w/{workspace}/ideas/templates`: a required
single-line name of up to 120 characters, an optional emoji icon, an optional single-line
description of up to 200 characters for when to use it, and a text of up to 5,000. The editor offers
one emoji from a short curated set; the server does not enforce set membership, but rejects ASCII
letters and digits, whitespace, and control characters, so a picker change needs no migration.
Templates follow the idea rules
above: shared or private, another author's private template is 404, members edit shared ones and
delete their own, owners delete any, an editor that started from an older revision gets 409, and a
member who leaves takes their private templates (`2027_01_04_000000_idea_templates` extends the
same trigger). "Use as idea" creates an idea with the template's name and text, shared or private
like the template; the template does not change and the idea does not point back to it.

Deliberately left out: a curated catalogue and categories (no data yet to shape them), the
transfer flow for private templates (one is shared by recreating it), and server-side search. The
page loads at most 500 templates, newest change first, and searches them in the browser by every
word of the query in the name, description or text, ignoring case and accents.

The same phase rounds out the idea editor, without new schema: images upload to the workspace media
library (`POST /w/{workspace}/media`, the existing endpoint) and attach through `media_ids`; the
column can change from the editor header, saved as the same placement request a drag sends; tags
are chosen and created from a popover; and an emoji from the same curated set goes in at the
cursor. Uploaded images are shared with the workspace, and an idea's images must have the idea's
visibility, so a private idea cannot take new images and an idea with images cannot be made
private from the editor.

### Feeds (phase 3)

`idea_feeds` and `idea_feed_items` store workspace-wide RSS and Atom subscriptions and their items
(`2027_01_06_000000_idea_feeds`). A workspace can follow up to 50 feeds. Any member can follow a
feed; the member who added it or an owner can unfollow it. Following reads the submitted address
once. If it is a web page, the app follows its declared RSS or Atom alternate link.

Fetching user-supplied addresses is new attack surface. Only HTTP and HTTPS addresses without
credentials are allowed. The app checks every resolved address and each of up to three redirects
against non-public ranges, then pins the request to a checked address. The overall feed-read
deadline is 15 seconds; the HTTP client has a 5-second connection timeout and a 10-second request
timeout. Response bodies are capped at 2 MiB while streaming. In local and test environments only,
`IDEA_FEEDS_TRUSTED_HOST` can allow one configured non-public address for local fixtures.

Refreshes use `ETag` and `Last-Modified` conditional requests. The `ideas:refresh-feeds` command
runs every five minutes without overlap. Each run claims up to 20 due feeds, reads up to 10 at a
time, and records each result separately from network I/O. A successful read schedules the next
one after 30 minutes. Scheduled failures back off exponentially, starting at one hour and capped
at 24 hours. A workspace's manual refresh skips feeds fetched within the last minute.

Articles are deduplicated by entry identifier within each feed, and only the 200 newest are retained
per feed. The reader shows up to 100 newest articles across the workspace or for one selected feed.
Titles and summaries are stored as plain text; article links allow only HTTP or HTTPS, and image
links require HTTPS.

"Save as idea" opens the idea editor filled from the article: its title, its summary and link as
notes, its link as the idea's source, and its image. The image is copied into the workspace media
library through the same fetcher (public addresses only, 5 MiB, JPEG or PNG only), so the idea does
not depend on the publisher keeping the file; copying the same image again reuses the stored file.
A copy left behind by a cancelled editor stays in the library, like any upload. A failed read tells
the person the cause (missing feed, readers refused, rate limited, server error, unknown domain or
timeout) instead of a generic error; the app never guesses another address on its own.

The idea editor and the post composer share one image component (`shared/components/`): library
picker, upload and Unsplash.

### Remaining phase

- **Phase 4 — Idea to post:** the Social composer opening prefilled from an idea, a feed item or a
  template remains planned. A feed article can already be saved as an idea, retaining its article
  URL as the idea's source.

## Consequences

- Social no longer knows about ideas: its lists, counts and actions lost the `idea` branches.
- The board loads up to 1,000 visible ideas in one page and says so when it leaves some out.
- Transfers and the media library read two tables of references (`post_media`, `idea_media`).
