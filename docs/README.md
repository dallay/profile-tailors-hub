# Documentation

This index describes the implemented Profile Tailors Hub and links to the product decisions,
developer guidance, and operational notes. The documentation is maintained in English. Read the
[system overview](architecture/system-overview.md) for C4 views, bounded contexts, and a map of
the main data, HTTP, and event contracts.

## Start here

- [Run the Hub locally](../README.md#get-started) for a working development setup.
- [Contributing](../CONTRIBUTING.md) for local checks and pull-request expectations.

## Product and architecture

- [Business identifiers](architecture/business-identifiers.md) — UUIDv7 keys, newsletter isolation and upgrade
  procedure.
- [System overview](architecture/system-overview.md) — current product scope, C4 context/container/
  component views, module boundaries, and contract map.
- [Profile Tailors Hub architecture](architecture/profile-tailors-rust-suite.md) — product decisions,
  publishing and link behavior, provider integrations, marketing, and platform operations.
- [Identity and workspaces](architecture/identity-and-workspaces.md) — enrollment, authorization,
  membership lifecycle, and transactional outbox rules.
- [Profile Tailors Hub readiness](architecture/pt-hub-readiness.md) — acceptance checks and the operator
  checklist before hosting.
- [Release versioning](architecture/release-versioning.md) — versioned deployable units, shared-input
  release intent, and activation checkpoints.
- [Social ownership and accounts](architecture/social-ownership-and-accounts.md) — proposed
  decision on workspace-owned Social content, channel accounts, authorization and live delivery.
- [Newsletter core gap matrix](evidence/newsletter-core-sdd.md) — current Newsletters capabilities
  with evidence, decisions D1–D9 approved for design direction on 2026-12-24, and the prioritized
  delivery slices.
- [Newsletter structured content](architecture/newsletter-structured-content.md) — the versioned
  block document for issue bodies, its storage beside the plain-text body, the server renderer and
  the rollback.
- [Newsletter send review and confirmation](architecture/newsletter-send-confirmation.md) — the
  server review of a draft before sending, the checks rerun at confirmation, and the snapshot of
  revision, audience rule, recipient count and sender that delivery uses.
- [Newsletter publication language](architecture/newsletter-publication-language.md) — the
  language a publication's issues declare in their email HTML, set by owners, and the removal of
  the temporary SonarCloud setting.
- [Newsletter one-click unsubscribe](architecture/newsletter-one-click-unsubscribe.md) — RFC 8058
  headers, the session-free POST, refusals, repeats, the per-reader rate limit and what remains
  unverified (DKIM coverage).
- [Feature switches](architecture/feature-switches.md) — turning products on and off for everyone or
  one workspace, what keeps running, and how to add or retire a switch.
- [Short-link slug namespace](architecture/short-link-slug-namespace.md) — the decision brief for
  the shared short-link name space, with the cost of each option.

## Testing and quality

- [Domain mutation tests](testing/domain-mutations.md) — critical business-rule mutation testing.
- [HTTP stress baseline](testing/stress.md) — local smoke and capacity workflows, thresholds, and
  safety boundaries.
- [Accessibility](../ACCESSIBILITY.md) — accessibility expectations and checks.

## Operations and security

- [Local Compose infrastructure](../infra/README.md) — PostgreSQL, Mailpit, social-provider WireMock,
  and Grafana/Loki/Prometheus monitoring.
- [Threat model](threat-model.md) — repository trust boundaries, security controls, abuse cases, and
  production checks.
- Start with the [operator checklist](architecture/pt-hub-readiness.md#operator-checklist-before-production)
  before hosting; the architecture guide documents current provider, worker, scheduler, and public
  redirect-process behavior.
- Review the [security policy](../SECURITY.md) for vulnerability reporting and handling.
- The repository documents local setup and test workflows, but does not define a production
  deployment topology, provider account, or production secrets. Those are decisions for the adopter.

## Source of truth

Documentation distinguishes current implementation from intended rollout. Route registration is in
`apps/hub/src/routes/`, persistence contracts and constraints are in `apps/hub/database/migrations/`, and runnable
checks are declared in `package.json`, `Cargo.toml`, and `.github/workflows/`. When docs and code
disagree, verify behavior against these sources and keep the documentation aligned.
