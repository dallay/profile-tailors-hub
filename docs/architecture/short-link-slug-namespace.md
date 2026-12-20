# Short-link slug namespace

## Current behavior

A short-link slug is a global name, not a workspace-scoped one.

- `apps/hub/database/migrations/2026_12_18_000000_create_short_links.rs` declares
  `slug VARCHAR(64) NOT NULL UNIQUE` on `short_links`, so the name is unique across every
  workspace in the instance.
- `crates/links-core/src/domain.rs` fixes the name shape: 3 to 64 characters, lowercase letters,
  digits and `-`, and never `up`, which the health route owns.
- `crates/links-core/src/infrastructure.rs` inserts with `ON CONFLICT(slug) DO NOTHING` and turns
  an empty result into `LinkError::Conflict`, which the HTTP layer answers with a 409.
- `apps/links-redirect/src/lib.rs` resolves a link with `GET /{slug}`. The public path carries no
  workspace, so a slug can only resolve to one destination.

The result is a cross-tenant availability problem. A member of one workspace can reserve a name
that another workspace wants, and the 409 is an existence oracle: it discloses that the name is
taken without saying which workspace holds it. The disclosure reaches archived links too, because
an archived row keeps its name in the unique constraint while its public redirect answers 404.
Because the same names appear in published profiles, the namespace is also a squatting surface.

## The decision

Two questions settle this, and both belong to the product owner rather than to the implementation:

1. Is a short-link slug a public, shareable name, like a handle, or an internal identifier that
   the operator never exposes?
2. Must a published link keep resolving at its current address?

The answer decides whether the uniqueness constraint can move to the workspace without breaking
the public contract.

## Options

### Option 1 — Keep the global namespace and reserve the curated names

The global constraint stays, and the platform adds a reserved list for the names it needs for
itself: `up`, `api`, `admin`, `login`, `www`, `mail`, and any other route the operator plans to
publish. A reserved name fails with its own error instead of a generic conflict.

Cost: one table or one constant list, one extra check in the link creation path, and a decision
about which names to hold. A workspace may already hold a name that the operator later wants to
reserve, so the list needs a collision policy: the operator reserves only names that no workspace
holds, the operator leaves the existing link serving and holds the name for new links only, or
the operator renames the existing link, which breaks its published address. The first two
policies leave the published links where they are and the resolution path untouched; the third
moves the published address of the affected links and needs a redirect for the old one.

Consequence: workspaces still compete for the same names. The conflict message becomes clearer,
but a workspace can still lose a name to another tenant, and it cannot tell whether the name is
reserved or taken.

### Option 2 — Namespace the uniqueness by workspace

The constraint becomes `UNIQUE(workspace_id, slug)`, so each workspace owns its names.

Cost: the highest of the three. The public path has to carry the workspace, which means a route
shape such as `/{workspace}/{slug}` and a resolution query that filters by it. Every published
link breaks unless the old shape keeps working through a global alias table, which reintroduces
the shared namespace under another name.

Consequence: the availability problem disappears, and the product gains a new cost. Short links
stop being short, and the redirect service needs a migration plan for the addresses already in
circulation.

### Option 3 — Keep the global namespace and the silent conflict

Nothing changes.

Cost: zero. Consequence: the squatting surface stays, and a workspace that loses a name has no
explanation.

## Recommendation

Option 1, unless the product decides that a slug is an internal identifier, in which case Option 2
becomes correct.

The recommendation follows from what the redirect service promises today: `/{slug}` is a public
address that appears in profiles and campaigns, and the instance resolves it without a workspace.
A globally unique name is the natural fit for that contract, and the audit's own first option
would trade a working public address for tenant isolation that the product never asked for. The
reserved list closes the part of the finding that is about the platform's own names, and a
clearer conflict message closes the part that is about the user's understanding.

Option 2 stays on the table as a product decision. If the operator wants short links to be
private to each workspace, the routing redesign and the migration of published addresses belong in
the same change, not in a constraint edit.

## What each option touches

Option 1 adds a reserved-name check to `crates/links-core/src/domain.rs` and to the insert in
`crates/links-core/src/infrastructure.rs`, plus a migration for the list if the operator grows it.
The public path and the resolution query stay as they are. The existing rows stay as they are
unless the operator chooses the collision policy that renames a link, and that policy adds a
redirect for the affected address.

Option 2 changes the constraint in a migration, changes the slug column to a per-workspace unique
index, and changes the redirect route and the resolution query in
`apps/links-redirect/src/lib.rs` and `crates/links-core/src/application.rs`. It also needs a plan
for the links already published, and a redirect map that keeps the old addresses working.

## Open questions for the product owner

- Which names must the platform hold back, and does the operator add to the list over time?
- When a workspace already holds a name that the platform wants to reserve, does the existing link
  keep serving, does the name stay open for new links only, or does the link move?
- Should a 409 explain that the name is taken, or that it is reserved, or only that it cannot be
  used?
- If short links stay public handles, should a workspace be able to pick a name that a public
  profile already shows, and should the operator moderate the list at all?
