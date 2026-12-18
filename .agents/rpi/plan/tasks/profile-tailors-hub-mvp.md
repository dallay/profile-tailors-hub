# Profile Tailors Hub MVP

## Route

Direct inline. Implement the existing approved plan in order, preserving the modular monolith, Hub
identity and workspace boundaries, simulated-provider CI, and user-confirmed publication-ledger
source of truth.

## Tasks

- [x] **RPI-001** — Rename the root Cargo package while preserving the `app` library contract, and
  align the existing architecture RFC with the LinkedIn-first Hub milestone.
- [x] **RPI-002** — Complete accessible Spanish/English and light/dark preferences, and localize the
  active console pages.
- [x] **RPI-003** — Add workspace-scoped Publishing navigation and a useful first-publication
  dashboard path; verify navigation and mobile behavior.
- [x] **RPI-004** — Close focused publishing coverage gaps and verify the simulated
  scheduling-to-delivery journey, accessibility, process roles, and Hub measurements.

## Acceptance criteria

- An invited, email-verified member can use an authorized workspace; registration remains closed by
  default.
- A member can connect LinkedIn or its simulator, save and schedule a text post in a selected time
  zone, see it in the calendar, and inspect its delivery state and external ID.
- Workspace isolation, atomic worker claims, and non-retryable `uncertain` outcomes remain enforced.
- The console supports Spanish and English, light and dark themes, keyboard navigation, useful
  first-use states, and narrow mobile layouts.
- No production DNS, identity-provider, workflow, or live LinkedIn changes are made without the
  stated prerequisites.
- Build/runtime measurements are recorded for this Hub; comparisons with the former application are
  made only with equivalent evidence.

## Evidence

- Initial inspection found the root package still used its template name; the worktree also
  contained unrelated/in-progress changes. Those changes were preserved.
- `cargo metadata --no-deps --format-version 1` reports package and binary `profile-tailors-hub`,
  with library target `app`.
- `cargo check --locked -p profile-tailors-hub`, `cargo fmt --check`, and
  `cargo clippy --locked -p profile-tailors-hub --all-targets -- -D warnings` — passed.
  `cargo test --test publishing` — passed 3/3, including concurrent claims and uncertain non-retry.
- `pnpm test` — passed 14/14. `pnpm types:check`, `pnpm build`, and scoped `vp check` — passed; all
  26 changed frontend files are formatted and lint/type clean. Repository-wide `pnpm check` still
  reports formatting issues across 212 files, so unrelated files were not mass-formatted.
- `pnpm test:e2e` — passed 4/4 with invitation/verification, simulator connection,
  draft/edit/schedule, localized validation and empty states, Axe checks in light/dark, calendar
  result, external ID, workspace switching, mobile drawer behavior, and no horizontal overflow.
- `git diff --check`, `bash -n scripts/saas-smoke.sh`, and `bash -n scripts/stress/run.sh` — passed.
- Warm Hub build baseline on macOS arm64 (`rustc 1.100.1`, Node `v26.13.1`, pnpm `12.29.0`):
  `cargo build --locked -p profile-tailors-hub --timings` 0.56 s; `pnpm build` 0.89 s.
- Runtime sample: ApacheBench 2.3, 200 requests at concurrency 5 per endpoint, isolated local
  PostgreSQL; authenticated `/` p95 30 ms, `/register` p95 5 ms, 0 failed requests. Web RSS after
  load: 52,800 KiB; 200 guest sessions persisted.
- Post-E2E process RSS samples: web 40,800 KiB, queue 33,040 KiB, scheduler 25,504 KiB. These are
  local single-run measurements, not comparisons with the former application.

## Status

Ready — all in-scope implementation and verification are complete; the real LinkedIn smoke remains
externally gated.

## Next step

No further in-scope code work remains. Run a live smoke only after approved LinkedIn permissions and
a controlled account are available; do not compare with the former app without equivalent workload
and environment evidence.