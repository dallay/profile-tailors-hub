# Security Hardening — Follow-up Work

Source: `.security/scans/profile-tailors-hub/daf24cf_20261220T083147Z/report.md`
Target branch: `main` (commit `5fee084`, the merge of pull request #39).

## Acceptance

- Only workspace `owner`s can read the subscriber list. Members keep the campaign list, the
  campaign drafting and the subscriber creation they had before.
- The waitlist records a marketing **request**, not a consent, in the column, in the code, in
  the platform administration screen and in the privacy policy.
- The short-link slug namespace has a written decision with its costs, so the product owner
  can settle it in one sitting.
- The deployment requirements of the hardening are written down: the marketing origin in
  `CORS_ALLOWED_ORIGINS`, a shared cache store for more than one instance, and the procedure
  for the unsubscribe links issued before the expiry landed.
- The security scan artifacts stay out of version control and keep their local copy.
- The cache cleanup workflow runs. It cannot run on `pull_request_target`, because GitHub
  blocks that event by default on public repositories.

## Tasks

- [x] **RPI-001** — Owner-only access to the subscriber list (F-11).
- [x] **RPI-002** — The waitlist records a marketing request instead of a consent (F-10).
- [x] **RPI-003** — Decision brief for the short-link slug namespace (F-04).
- [x] **RPI-004** — Deployment requirements and the unsubscribe reissue procedure.
- [x] **RPI-005** — The security scan artifacts leave version control.
- [x] **RPI-006** — The cache cleanup workflow runs on a trigger GitHub still allows.

## Notes

- **F-04** is a public contract decision, not a code change: the redirect service resolves a
  slug alone, so a per-workspace uniqueness needs a routing redesign and breaks published
  links. RPI-003 delivers the decision material, not the change.
- **F-10** keeps the waitlist flow as it is. The audit accepts documenting the legal basis as
  an alternative to a confirmation step, and the column name has to stop claiming a consent
  that nobody proved.
- **F-11** follows the same rule the audit asked for and that F-01 already applied: the owner
  role guards the subscriber data.
- **RPI-005** keeps the scan artifacts on the machine that produced them. The report is shared
  outside the repository, and the directory is ignored from now on.

## Evidence

- RPI-001: `apps/hub/tests/newsletter_authorization.rs` — a member gets no subscriber rows,
  an owner gets them. The frontend contract is in
  `apps/hub/tests/frontend/newsletter-owner-actions.test.mjs`.
- RPI-002: `apps/hub/tests/platform.rs` — the waitlist entry carries the request field, and
  the platform administration screen names it as a request. The frontend contract is in
  `apps/hub/tests/frontend/platform-admin.test.mjs`.
- RPI-003: `docs/architecture/short-link-slug-namespace.md`.
- RPI-004: `README.md` and `../../../../docs/architecture/pt-hub-readiness.md`.
- RPI-006: the shared cache maintenance workflow was proved to start and succeed on a probe
  branch before it replaced the blocked one. The review round of pull request #40 replaced it
  with a local cleanup job, because the shared helper reads a single page of caches and matches
  the cache type by the first segment of the key, which never matches the pnpm cache of this
  repository.

## Gaps

- **F-04** stays open as a product decision. The brief ships the options and a
  recommendation; the constraint moves when the owner picks one.
- The privacy policy wording for the waitlist states what the system does today. A legal
  review still has to confirm that it matches the operator's actual sending practice.
