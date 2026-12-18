# Workspace Invitation Boundary Refactor

## Acceptance

- Remove the unused workspace application ports and helpers without changing invitation behavior or transaction ownership.
- Document the existing HTTP handler → Laravel adapter → domain/database boundary, including atomic outbox writes.
- Keep invitation security and membership guarantees unchanged.

## Tasks

- [x] **RPI-001** — Delete `src/workspaces/application.rs` and remove its module export; run the workspace HTTP and domain tests.
- [x] **RPI-002** — Update `docs/architecture/identity-and-workspaces.md` to show the adapter's policy, transaction, and outbox responsibilities.

## Evidence

- `cargo test --test workspaces` — 4 passed.
- `cargo test workspaces::domain::tests` — 8 passed; the build compiled with the deleted application module.
- `git diff --check -- docs/architecture/identity-and-workspaces.md src/workspaces/mod.rs src/workspaces/application.rs` — passed.
- Rust source search found no remaining `workspaces::application` references.

## Progress

RPI-001 and RPI-002 are complete. Existing invitation security and membership guarantees remain unchanged.