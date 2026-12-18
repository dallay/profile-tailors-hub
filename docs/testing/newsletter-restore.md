# Newsletter backup and restore rehearsal

Run `scripts/rehearse-newsletter-restore.sh` from the repository root. It requires Docker,
Node.js, OpenSSL and the Rust toolchain, plus access to the PostgreSQL image used by the
smoke tests. The script creates an unpublished, network-isolated disposable PostgreSQL
container and a temporary loopback bridge; it does not accept a database URL or an existing
backup. It overrides the application's database settings, app key and delivery drivers. Its
fixtures contain only synthetic addresses. The container and temporary dump are removed on exit.

The rehearsal applies the current application migrations to a fresh source, creates a queued
campaign with an uncertain delivery and a global suppression, and makes a custom-format
`pg_dump`. It restores the dump into a second empty database with `pg_restore --exit-on-error`,
changes the synthetic source after the dump, and checks that the restored delivery remains
uncertain with its reconciliation progress, that the suppression survives, and that migration
history and a subsequent application migration are consistent, and that a restored ID sequence
can allocate a new subscriber. No web process, queue worker,
scheduler or real provider is started. A passing test validates this local workflow only; it
does not validate a particular production backup, encryption key, external object storage or
point-in-time recovery.

## Controlled recovery exercise

Before accepting real data, exercise the actual backup and restoration procedure in a separate,
access-controlled environment using a copy of the intended backup and the corresponding application
key from the secrets manager. Keep network access to mail and social providers, public routes,
workers and schedulers disabled in the restored environment. Check decryption of a controlled
fixture, schema compatibility, tenant isolation, consent and suppression records, uncertain
claims and reconciliation state, and any externally stored objects. Measure the age of the
backup and the time until verification completes against the chosen recovery objectives. Record
the artifact version, migration state, checks performed and observed times without recording
subscriber data, tokens, credentials or message contents. Remove the isolated copy according to
the environment's data-handling rules.

For rollback, stop new dispatches and drain workers first. Verify that the previous binary is
compatible with the schema and that queue and provider outcomes are reconciled before resuming;
a database snapshot alone cannot undo a message already accepted by an external provider. Do not
replay uncertain deliveries automatically. External monitoring must independently alert on an
unreachable application or database and on a missing scheduler heartbeat; the dashboard stored
in the same database is not independent monitoring.
