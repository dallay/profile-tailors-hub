# Feature switches

Platform administrators turn products on and off from **Platform administration → Features**,
without a deployment. The first switches cover Ideas, Social, Newsletters, Feedback and Links.

## Which value applies

The first value found wins:

1. the workspace's own value;
2. the value for everyone;
3. the default in code (`Feature::default_enabled`), which is on for the five products.

Each value is a row in `feature_switches`; a row without a workspace is for everyone. No row means
"follow the next one", so choosing **Follow everyone** deletes the row.

Turning a product off for everyone does not override workspaces that have it on. That is how a beta
works: off for everyone, on for a few. The screen shows how many exceptions each product has. To
turn a product off without exceptions, also clear those.

Values are read on every request and are not cached, so a change applies to the next one.

## What turning a product off does

- Every `/w/{workspace}/…` route of the product answers 404 before its handler runs.
- The product leaves the menu and the dashboard.
- Nothing is deleted. Turning it back on restores everything.

These keep working on purpose:

- posts, issues and feeds already scheduled or queued, and all workers and console commands;
- public newsletter pages, including unsubscribe, and provider webhooks;
- public short links;
- the media library and Unsplash search, which Ideas and Social share;
- the OAuth callback, which has no workspace in its address.

> [!WARNING]
> With Social off, nobody can see or cancel a scheduled post from the app, and it will be published.
> A switch is not an emergency stop for deliveries.

## Add or retire a switch

To add one, add a variant to `Feature` in `apps/hub/src/features.rs`, wrap its routes in
`require_feature` in `src/routes/web.rs`, and add its name to the frontend types and menu. Return
`false` from `default_enabled` for a beta. No migration is needed. A test fails when a
`/w/{workspace}/…` route belongs to no product and is not listed as shared.

To retire one, remove the variant and its guard. Rows with unknown names are ignored, and a later
migration can delete them.

## Why not `laravel::feature`

The framework's feature module suits experiments per user. It does not fit here:

- it has no "follow everyone" state, so each product would need two flags;
- it stores a value the first time it is read, so a later change for everyone would not reach
  workspaces that had already been read;
- it stores the workspace as text without a foreign key, which leaves rows behind when a workspace
  is deleted.

## Deployment

Run the migration before starting the new release: every signed-in page reads the table. It only
creates a table. To roll back, start the previous release, which ignores it.
