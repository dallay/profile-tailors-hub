# Contributing to Profile Tailors Hub

Read the [Code of Conduct](CODE_OF_CONDUCT.md) and check existing issues and pull
requests before starting. Open bugs and proposals in this repository so they can
enter triage; report vulnerabilities privately as described in the
[Security Policy](SECURITY.md).

## Local development

Follow the [setup guide](README.md#get-started). Install the project's
Git hooks with `pnpm hooks:install` after installing dependencies. For Rust
integration tests, set `TEST_DATABASE_URL` to a disposable PostgreSQL database, never to
development or production data. The pre-push hook uses it too; without it, the hook starts
its own PostgreSQL container with Docker and removes it afterwards.

For documentation and workflow changes, install `yamllint==1.37.1`,
`actionlint@1.7.12` (`go install github.com/rhysd/actionlint/cmd/actionlint@v1.7.12`),
and `lychee@0.23.0` (`cargo install lychee --version 0.23.0 --locked`). Run
`pnpm lint:markdown`, `pnpm lint:links`, `pnpm lint:yaml`, and `pnpm lint:actions`
as applicable.

Run the checks relevant to your change. For Rust, use `cargo fmt --all -- --check`,
`cargo clippy --all-targets -- -D warnings`, and `just test-rust` (or `make test-rust`).
These commands use `scripts/test-rust.sh` to require an
explicit PostgreSQL `TEST_DATABASE_URL`, rather than the application’s development
connection. For a targeted run, pass a Cargo command to the same launcher, such as
`sh scripts/test-rust.sh cargo test -p profile-tailors-hub --test newsletters`. Use
`bash scripts/test-rust-disposable.sh` in its place to get a container for that run, as the pre-push
hook does. For the frontend, use
`pnpm run test:workspace` (or `just test-frontend` / `make test-frontend`, which runs `@profiletailors/hub`,
`marketing`, and `@profiletailors/shared-web`; use `pnpm test` for `@profiletailors/hub` only) and
`pnpm run types:check`. Run `pnpm test:e2e` for user-facing flows affected by
the change.

## Disposable PostgreSQL image in CI

Rust, Playwright and stress tests use the same official PostgreSQL 19 Alpine OCI index, pinned in
`scripts/ci-postgres-image.sh`. The pre-pull step tries ECR Public first and switches to Docker Hub
only on a recognized registry quota error. Both references pin the same digest; consumers run
with `--pull=never` in GitHub Actions and reject missing or unexpected selections. Local disposable
tests retain pull-if-missing behavior without needing CI environment variables.

To update PostgreSQL's image, inspect both official tags with `docker buildx imagetools inspect` and
verify the same index digest and Linux AMD64/ARM64 platform manifests in both registries before
updating the shared digest and regression fixtures. Inspect each registry by the new digest as well;
if equivalence cannot be proved, do not switch to a different image or an arbitrary registry.
Run the pull-policy/lifecycle regression tests and the normal CI suite against the new digest.

## Pull requests

- Keep the change focused; link the related issue and document relevant trade-offs.
- Keep business rules in the domain or application layer, independent of framework
  and persistence details. See the [architecture docs](docs/architecture/).
- Include before/after evidence and validation results. Use inline screenshots or
  video for UI work; use a test, flow diagram, or observable result for backend work.
- Never commit secrets, customer data, or sensitive screenshots. Keep required
  checks intact and address review feedback before requesting merge.

## Affected CI checks

The [CI impact filters](.github/ci-impact.yml) select expensive steps from the exact event diff;
required job names are retained. The job summary records the event commit and selected checks.

| Change | Expected remote checks |
| --- | --- |
| Only repository documentation explicitly excluded by the filters | Documentation, configuration, dependency audit, shared-web coverage, and required job reporting; no Rust, app build, browser, mutation or stress steps |
| Marketing application only | Marketing typecheck, tests, build, SEO and Lighthouse, plus integrated browser, frontend and stress validation; no Rust coverage or domain mutation steps |
| Hub, redirect or Rust crate only | Rust coverage, domain mutation, integrated frontend, browser and stress validation; no independent marketing build |
| `shared/web/` only | Marketing and integrated frontend, browser and stress validation; no Rust coverage or domain mutation steps |
| Other shared or unknown inputs, root configuration, or uncertain comparison | Full validation |

Use the actual step results and report any intentionally skipped steps. A green required job does
not imply that every step ran. App content and build inputs are not repository-only documentation.
CI impact selection is distinct from [release intent](docs/architecture/release-versioning.md);
it does not publish artifacts or authorize deployments. Merge Queue activation still requires
verified support from all required checks.

## Database and architecture quality gate

Correct verified security, integrity and correctness regressions before adding features to the affected
bounded context. Keep corrective changes small and independent; do not make a new feature depend on an
unreviewed workaround. A green build alone is not evidence that a design is safe or appropriate.

For changes to persistence, read models, authorization, background delivery or architecture, include
the applicable evidence below in the pull request. Use the existing tests and CI gates; do not introduce a second
suite or a new dependency merely to demonstrate compliance. Explain why a category is not applicable
rather than ticking a box. Keep real customer data, credentials and provider calls out of validation.

| Changed behavior                                 | Evidence required before review                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
|--------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Schema, identifiers or tenant relationships      | Document cardinality, ownership, keys, nullability, uniqueness and deletion semantics. Use database-enforced constraints (including composite tenant/publication keys when relationships can cross scopes). Test valid writes and rejected cross-tenant or wrong-parent writes against migrated PostgreSQL, not only an application mock.                                                                                                                                                                                                                                          |
| Migrations, backfills or rollout                 | Test a fresh database and an upgrade from representative old rows; describe ordering, lock and data-volume implications, mixed-version writers, reversibility or forward recovery, and a safe stopped cutover when needed. Never edit an applied migration or run the production migration as part of review.                                                                                                                                                                                                                                                                      |
| Query, list, analytics or read model             | Bound the work and response size, use stable ordering with a unique tie-breaker, and distinguish page counts from tenant-wide totals. Test multiple pages, empty/last pages, filters, ordering ties and scope. For a material query or index change, supply before/after `EXPLAIN (ANALYZE, BUFFERS)` on disposable PostgreSQL with stated row counts, tenant skew, data distribution and engine version; compare actual scans, rows examined, buffers, index size and write cost. Do not equate synthetic timings to production latency or hard-code wall-clock thresholds in CI. |
| API, commands or authorization                   | Exercise the allowed path and genuinely forbidden owner/member/outsider or cross-account paths. Test identifiers and request shapes that attempt to escape the scope, and check persisted outcomes and error behavior.                                                                                                                                                                                                                                                                                                                                                             |
| Workers, external delivery and concurrent writes | State the authorization and transaction boundaries. Use deterministic barriers or independent database sessions to test revocation, contention, replay/duplicates, stale claims, idempotency and uncertain provider outcomes as applicable. Fake the provider, not the database; never make real sends. Explain any unavoidable external consistency boundary rather than promising atomicity across a network call.                                                                                                                                                               |
| Architecture, patterns or data structures        | Identify the owning bounded context, invariants, responsibility boundaries and the simpler alternative considered. Justify access pattern, asymptotic work, security and maintainability trade-offs; avoid speculative caches, abstractions, patterns, tables or indexes without evidence. Use an ADR when a durable architectural decision is introduced.                                                                                                                                                                                                                         |

Use real PostgreSQL integration tests for affected persistence behavior. The required **Rust** CI job
runs the workspace with coverage on a PostgreSQL service for Rust changes, and Chromium journeys for
integration changes. The existing frontend, Compose, stress and domain-mutation gates complement
this, but domain mutation tests cover selected identity/workspace decisions, not arbitrary SQL or
worker races. A missing or unreachable fixture is a test failure, not a reason to skip tests, substitute a different database, or declare the
suite green. Run the full suite before publishing; clearly distinguish focused local checks, full
local checks, remote CI and production verification.

The independent reviewer or repository owner evaluates the actual changed behavior, negative tests,
plans, migration risks and alternative design. Test results and CI must match the current commit;
agent self-review is not independent approval. Resolve applicable review findings and explain invalid
ones with evidence. Stop if a verified regression or missing required evidence remains. An exception
requires explicit owner acceptance of the specific uncovered risk, mitigation and follow-up; it must
not weaken an existing required check or imply that an unverified behavior passed.
