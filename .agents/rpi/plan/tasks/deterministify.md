# Deterministify Repository Conventions

## Route

Direct inline. The user accepted the proposed rules, baselines, one-line fixes, and workflow wording update, then
authorized documentation pruning, mined-convention documentation, and opening a PR. Exclude the pre-existing unrelated
change in `tests/newsletter_webhooks.rs` from the PR.

## Tasks

- [x] **RPI-001** — Add Rust convention checkers and red/green tests in `tests/conventions.rs`, including shrinking
  baselines for handler verbs.
- [x] **RPI-002** — Add frontend convention checks and shrinking baselines in `tests/frontend/conventions.test.mjs`.
- [x] **RPI-003** — Apply accepted one-line fixes: pin GitHub Actions, use `cn()` for conditional classes, and translate
  `verify-compose.yml` step names to English.
- [x] **RPI-004** — Add `Enforced by:` references beside the written conventions; verify focused tests and relevant
  checks.
- [x] **RPI-005** — Prune the written conventions that a rule now enforces to what the rule cannot say: the convention,
  its reason, and the rule that holds it.
- [x] **RPI-006** — Document the mined conventions that no file stated: crates that read neither environment nor clock,
  the framework-agnostic `shared/web/` package, and one folder per UI component.
- [x] **RPI-007** — Publish the change as a pull request against `main` from `chore/deterministify-conventions`.

## Acceptance

- Every accepted convention has a deterministic check, an isolated negative/positive rule test, and a baseline that
  fails when an entry no longer violates the rule.
- CI's existing Rust and frontend test commands run all new rule tests; no new dependencies are added.
- The accepted handler and raw-form baselines match existing violations and only shrink.
- No unrelated working-tree changes are modified.

## Evidence

- RED — `cargo test --test conventions` — `github_actions_are_pinned_to_commit_shas` reported 8 unpinned references
  before the pin fix.
- RED — `cargo test --test conventions` — `authentication_endpoints_are_rate_limited` reported the missing
  `GET /verify-email/{id}/{hash}` route definition before the verb map was corrected.
- RED — scan of `resources/js` — 6 ternary class bindings in 4 files before the `cn()` fix; 0 after.
- GREEN — `cargo test --test conventions` — 25 passed, 0 failed.
- GREEN — `node --test tests/frontend/*.test.mjs` — 44 passed, 0 failed (9 new).
- GREEN — `cargo clippy --all-targets` — no warnings; `cargo fmt --check` — clean.
- GREEN — `vp check` — no lint, format, or type errors in the changed files; `vp check --fix` applied to the changed
  frontend files and the new test file.
- GREEN — `markdownlint-cli2` — 0 issues; `uvx yamllint --strict .yamllint .coderabbit.yaml .github/workflows/*.yml` —
  exit 0.
- GREEN — `actionlint` — 1.7.12 reported no findings on the four changed workflows.
- GREEN — every `Enforced by:` reference resolves to a real test: 21 references checked against the Rust and frontend
  suites.
- PRE-EXISTING — `vp check` still reports formatting drift in `docs/marketing/lighthouse/baseline.json` and
  `docs/marketing/lighthouse/lighthouserc.json`; those files are untouched by this work.
- Working tree already contained a user change in `tests/newsletter_webhooks.rs`; it was left untouched and stays out of
  the pull request.

## Conflict resolution

`main` advanced with the monorepo layout change (pull request #35), which moved the application
into `apps/hub/` and renamed the test locations. The merge conflicted on the frontend rule suite
only, and the rules had to follow the new layout:

- `tests/conventions.rs` became `apps/hub/tests/conventions.rs`; the rules that reach outside the
  application now use `../../.github/workflows` and `../../crates`.
- `tests/frontend/conventions.test.mjs` became `apps/hub/tests/frontend/conventions.test.mjs`; the
  suite now anchors on the repository root and names the application files `apps/hub/resources/...`.
- The layout line for `shared/web/` was removed from the application-relative list in
  `.agents/AGENTS.md`, because `main` already states that the reusable code lives in `crates/` and
  `shared/`.
- The local change in `tests/newsletter_webhooks.rs` was stashed for the merge and restored after it.

## Review round

The pull request review asked the rules to read code instead of text. Every finding was checked
against the current source before the change, and the rules now parse what they need:

- The Axum extractors come from the import paths, and a mention inside a comment does not count.
- The workflow scan reads the `.yml` and the `.yaml` extension, and a directory that cannot be read
  fails the rule instead of scanning nothing. The same applies to the migrations, the models, the
  outbox sources, the environment scan and the handler scan.
- A handler counts as routed when it is `pub`, `pub(crate)` or `pub(in crate)`; `pub(super)` and
  `pub(self)` stay out. A field counts the same way, so `pub(crate) email` is reported.
- The payload of an event resolves through the module of the implementation and its import, so an
  unrelated struct with the same name is not reported. An ambiguous payload stays unresolved.
- The credential rule serializes a populated user and asserts that neither key appears, instead of
  reading the line before a field.
- The `down` function, the `refresh_database()` call and the module declarations are matched as
  code, so a comment or an inline module does not pass.
- The class attribute is read through its closing quote and the conditional is a ternary, so the
  optional chaining is not a violation.
- The shared imports accept both quote styles, and the props rule needs a typed `defineProps`.
- Every UI component folder needs an `index.ts` entry point.

Evidence after the change:

- GREEN — `cargo test --workspace` — 27 binaries, 0 failed; the convention suite has 29 tests.
- GREEN — `pnpm --filter @profiletailors/hub run test` — 46 passed, 0 failed.
- GREEN — `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, `vp check`,
  `pnpm run types:check` (93 files), `markdownlint-cli2`, `yamllint --strict`, `actionlint`.
- GREEN — every `Enforced by:` reference still resolves: 21 references checked.



- `tests/conventions.rs` — 33 handler verbs in 6 handler files (CRUD-only rule).
- `tests/frontend/conventions.test.mjs` — 9 raw `<form>` elements in 7 files, 1 internal raw `<a>` in `Newsletters.vue`.

## Progress

Complete. The user accepted the prune and document steps and asked for a pull request. The hook step stays out of scope:
`lefthook.yml` already lints the staged files before every commit, so the CI gates stay the single source of truth.
