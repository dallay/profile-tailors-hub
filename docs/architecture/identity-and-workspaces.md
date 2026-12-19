# Identity and workspaces

## Boundaries

Identity owns credentials, email verification, and sessions. Workspaces owns tenant membership,
roles, selection, invitations, and lifecycle. The web and database adapters translate framework
types; business policies and event DTOs need neither Laravel nor Vue. Data and product queries
must authorize the authenticated, verified user against the target workspace on each request.
A session's selected workspace is a navigation preference, never a permission grant.

Public signup is disabled unless `REGISTRATION_OPEN=true`. Opening it changes enrollment only;
it does not disable email verification. The operator bootstraps the first owner via
`cargo run -- identity:bootstrap`. Open signup and invite enrollment create one personal workspace
in the same transaction as the account. A private invitation also joins the invited workspace;
a copied link is not proof of mailbox ownership. The account must verify its current email
before workspace routes are accessible. Existing users accept only invitations for their
verified address. Use HTTPS and a single canonical `APP_URL` in production.

## Consistency and events

```mermaid
flowchart LR
  UI["Vue / shadcn-vue"] --> Web["Laravel HTTP handlers / session"]
  Web --> Identity["Identity use cases"]
  Web --> WorkspaceAdapter["Laravel workspace adapter"]
  WorkspaceAdapter --> WorkspaceDomain["Workspace domain policies"]
  Identity --> Tx["PostgreSQL transaction"]
  WorkspaceAdapter --> Tx
  Tx --> Records["Accounts, workspaces, memberships"]
  Tx --> Outbox["Durable versioned event outbox"]
  Outbox --> Consumer["Scheduled bounded consumer"]
```

Workspace invitation handlers call the Laravel workspace adapter for issue, list, revoke, and
accept operations. The adapter applies policies from the workspace domain and owns row locking,
invitation persistence, and outbox writes. It commits each state change and its event in one
database transaction.

Local authorization invariants do not depend on delivery timing. A failed workspace or event
write rolls back its identity operation. Email verification and password
reset use framework-generated short-lived links and the framework's encrypted queued mail.
Production replicas must share a database/Redis backed cache and session store and an
operational queue; the development log transport is local only.

Event payloads carry identifiers and state transitions only: no passwords, tokens, email
addresses, or session data.
  **Why**: The outbox is durable and retried, so a secret inside a payload outlives the request
  that created it.
  Enforced by: cargo test · conventions::outbox_event_payloads_exclude_secrets

Workspace state changes are serialized by the workspace row. The last owner transfers before
leaving if members remain. Leaving an empty workspace archives it for 30 days; a sole owner
can permanently delete with fresh password proof. Pending invitations are revoked when
archived. Recovery and purge must not regrant unrelated access. Product-owned data should
reference the workspace with explicit lifecycle/retention policy before production adoption.

The outbox is not a message broker. It gives local consumers atomic commit and acknowledgement;
external integrations must use stable event IDs and idempotent handlers instead of making
network calls in a database transaction. Use `outbox:dispatch` in the scheduler. Adding new
consumers or changing event payload contracts requires an explicit version.
