# Ideas: the content garden

**Status:** Proposed. The scope and the four phases were agreed with the repository owner on
2026-12-31; each phase lands in its own pull request after the previous one is merged.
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
- **Groups and tags** belong to the workspace: any member adds or renames one; whoever added it or
  an owner deletes it. Unassigned is not a row but every idea without a group. Every workspace
  starts with To do, In progress and Done, stored without a name (`preset`) so the page shows them
  in the reader's language until someone renames them.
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
`entity = 'idea'` so an undo still finds it, and deletes the source posts. `posts.idea` and
`posts_tenant_ideas` stay for this release because the previous release reads them during a
rollout; an idea that release saves after the migration ran stays a post until a later migration
moves the remainder and drops the column. Covered by `tests/ideas_migration.rs`.

### Later phases

1. Board (this decision).
2. Templates: workspace templates that become ideas or posts.
3. Feeds: RSS and Atom subscriptions refreshed by a scheduled command. Fetching user-supplied URLs
   is new attack surface: only http and https, every resolved address and every redirect checked
   against non-public ranges, a timeout, a body cap, conditional requests, and retention of the
   newest items per feed.
4. Idea to post: the Social composer opens prefilled from an idea, a feed item or a template.

## Consequences

- Social no longer knows about ideas: its lists, counts and actions lost the `idea` branches.
- The board loads up to 1,000 visible ideas in one page and says so when it leaves some out.
- Transfers and the media library read two tables of references (`post_media`, `idea_media`).
