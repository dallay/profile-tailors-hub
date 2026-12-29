# Publishing Hourly Calendar

## Acceptance

- Replace the weekly day-card grid with a Sunday-to-Saturday, 24-hour timeline that places publications in the correct
  local day and hour.
- Let users create a post from a future time slot and edit scheduled entries without changing the existing API or
  persistence contract.
- Keep list and month views, timezone selection, DST validation, and responsive overflow behavior available.
- Provide accessible, localized day and time labels for the timeline and its publication actions.

## Tasks

- [x] **RPI-001** — Add failing frontend tests for Sunday-first week dates and hourly slot placement.
- [x] **RPI-002** — Implement the weekly timeline and connect slot creation/editing to the existing publishing editor.
- [x] **RPI-003** — Extend the SaaS browser flow to verify scheduled posts render in the weekly timeline; run relevant
  checks.

## Evidence

- RED — `node --test tests/frontend/publishing-calendar.test.mjs` — 2 expected failures because the Sunday-first planner
  and local-hour helper do not exist yet.
- GREEN — `pnpm test` — 35 passed, including Sunday-first ranges, boundary-safe navigation, validated local-hour
  parsing, and all 24 timeline hours.
- `pnpm check` — all 559 files formatted; no warnings, lint errors, or type errors in 543 files.
- `pnpm types:check` — no type errors in 93 files.
- `node --check e2e/saas.spec.mjs` — passed.
- `SAAS_SMOKE_GREP='two accounts share an invited workspace' pnpm test:e2e` — targeted browser journey passed with
  isolated database migrations and demo-seed checks.
- `git diff --check` — passed.

## Progress

All three tasks are complete. The hourly calendar uses the existing publishing API and editor; list and month views
remain available, and no unrelated working-tree changes were touched.