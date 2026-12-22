# Business identifiers

The Hub requires PostgreSQL 18 or later. Users, workspaces, memberships, invitations,
posts, media files, links, waitlist entries, audit records and newsletter entities use
UUIDv7 primary keys. Rust uses `uuid::Uuid` and sends canonical strings to Vue and JSON
consumers. The framework generates keys for user models. The workspace adapter generates
keys before issuing domain events. SQL inserts can use the database default and
`RETURNING id`. A database check rejects other UUID versions on these primary keys.

Relationships such as deliveries and social connections retain composite keys. Queue
rows, the outbox dispatch cursor and the activity deduplication key retain internal numeric
identifiers. The dashboard receives a UUIDv7 activity ID. Provider IDs, short slugs, referral codes and secret tokens have separate
contracts. A UUID reveals its approximate generation time and grants no permissions.
Preserve membership checks on every protected operation.

A delivery must reference a campaign and subscriber in the same publication.
Both parents already bind that publication to their workspace. A provider suppression
must match the subscriber's workspace. A sequence step execution must match the run's
sequence and publication, and the campaign must belong to that publication.

## Upgrading an existing installation

1. Plan downtime for table rewrites and index rebuilds. Stop incoming writes and
   scheduling, then drain queues (including external brokers) and finish active
   newsletter sequences with the old release. Stop workers and the redirect service.
   Resolve in-flight provider requests before changing any identifiers. The migration
   checks database jobs and active sequence runs. It cannot inspect external queues.
2. Take a consistent backup and verify a restore with the existing application key.
   Keep the old binary and configuration with the backup. Check that existing deliveries,
   suppressions and step executions satisfy the rules above. Resolve any discrepancies
   with the data owner before proceeding.
3. Run `pnpm hub migrate` with the new release. The first migration uses a temporary
   mapping per entity, rewrites references and outbox payloads, and restores foreign
   keys. It assigns migration-time UUIDs in legacy ID order. A private lookup preserves previously
   issued encrypted unsubscribe links until their original expiry. It only stores
   legacy workspace and subscriber pairs for existing subscribers and cascades on
   deletion. The second migration backfills publication and sequence references and validates the new constraints.
   Each migration commits independently. If validation fails, keep writers stopped.
4. Invalidate old sessions, clear cached responses and restart all services on the
   same release. Ask users to sign in again. Replace old numeric bookmarks, embedded
   signup URLs and archive links. Reissue outstanding signed verification URLs and
   temporary media grants. Short-link slugs stay unchanged. Do not replay old serialized
   jobs against the new schema.
5. Check login, workspace selection, an existing campaign, a short redirect and the
   outbox projection before reopening traffic. To roll back, restore the pre-upgrade
   backup and old binaries together while writes are still paused. A binary downgrade
   alone cannot read UUID columns.
