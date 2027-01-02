# Release versioning and deployment units

Status: accepted design; release PR planning enabled (checkpoint C4a). No tag creation,
publication, or deployment is enabled by this checkpoint. The release readiness and restore
proof are tracked in
[DALLAY-868](https://linear.app/dallay/issue/DALLAY-868/choredeploy-establish-private-hub-release-and-restore-proof).

## Context and decision

This monorepo contains deployable applications and internal building blocks. Hub web, workers,
and scheduler are modes of the same executable and must run the same image revision. The redirect
is a separate service, but shares PostgreSQL and `links-core` with Hub. Marketing is a static
Astro application, built independently. Social, newsletters, media, links, and future Feedback are
modules of Hub, not independently released services.

Use a single manifest-driven Release Please release PR, with component-specific versions and tags:

| Unit | Initial version | Tag | Release artifact |
| --- | --- | --- | --- |
| Hub | `0.1.0` | `hub-v0.1.0` | One OCI image used by web, worker, scheduler |
| Redirect | `0.1.0` | `links-redirect-v0.1.0` | Separate OCI image |
| Marketing | `0.2.28` | `marketing-v0.2.28` | Static build |
| Links core | `0.1.0` | `links-core-v0.1.0` | None (internal metadata) |
| Media dedup | `0.1.0` | `media-dedup-v0.1.0` | None (internal metadata) |
| Shared web | `0.1.0` | `shared-web-v0.1.0` | None (internal metadata) |

Initially, the Rust core (Hub, Redirect and the two private Rust crates) has a synchronized
version. The `linked-versions` and `cargo-workspace` plugins keep its version and Cargo.lock
consistent; `node-workspace` propagates a changed `shared/web` to its actual dependent, marketing,
without replacing `workspace:*`. Independent Redirect versioning requires an explicit compatibility
contract and an upgrade test against the previous schema and Hub version. Keep private library
metadata in GitHub releases/tags only; do not publish their packages or build registry artifacts.
All releases are marked prerelease and do not select a global repository latest release.

The manifest starts at `0.0.0` for each path because there are no existing releases/tags in this
repository; initial-version settings retain existing version floors and define the first genuine
release. The bootstrap SHA is the reviewed baseline, not a synthetic release. This avoids replaying
unrelated repository history. An initial release still requires a reviewed, releasable commit for
each intended component; no fake tags or history are created. A dependency-only initial marketing
candidate may advance its existing package version (`0.2.28` to `0.2.29`).

Use the official Release Please action pinned to
[`27f1e904f8f8f51ba798e71484ab92895a74d0dc`](https://github.com/googleapis/release-please-action/releases/tag/v5.0.4)
(v5.0.4, bundled engine 17.13.1), after the activation checkpoint verifies the pin and permissions.
The manifest disables PR-body commit overrides in favor of reviewed conventional commits and avoids
multiple concurrent release PRs. This is a release planner, not a deployment mechanism.

## Shared build inputs and release intent

Release Please assigns a commit by configured component directory; shared assets and root
lockfiles are not implicitly assigned to all consumers. Do not equate release selection with CI
impact detection. A native workspace dependency graph works when the changed source has its own
configured component, but it does not solve arbitrary shared/root paths.

Use this explicit release-intent routing (separate from CI impact detection):

| Changed input | Required release intent for deployable components |
| --- | --- |
| Hub, Redirect, links-core or media-dedup code | Core pair, via linked Rust versions |
| `shared/web/` runtime changes | Marketing via node-workspace; reevaluate if Hub becomes a runtime consumer |
| Marketing code, public pages or content | Marketing |
| `shared/assets/` consumed by Hub or Marketing | Hub and Marketing |
| `Cargo.toml`, `Cargo.lock`, `.cargo/`, Rust toolchain, Dockerfile and Bake inputs | Core pair |
| `package.json`, `pnpm-lock.yaml`, `pnpm-workspace.yaml`, Node/build inputs shared by apps | Hub and Marketing |
| Repository documentation only | None; do not run packaging or deployment |

For a release-relevant change in a non-component path that requires immediate publication,
include a real explanatory change in
[`apps/hub/RELEASE-NOTES.md`](../../apps/hub/RELEASE-NOTES.md) and/or
[`apps/marketing/RELEASE-NOTES.md`](../../apps/marketing/RELEASE-NOTES.md) in the same PR, using a
releasable Conventional Commit type (e.g. `fix` for a runtime dependency update). The note is the
shared-input release intent, not a replacement for Release Please's generated changelog. Where
an existing path change already supplies the required attribution, no extra marker is necessary.
Do not change release notes merely to trigger a release for documentation.

Ordinary PRs use the existing CI tests and Conventional Commit title check. Release Please is the
source of truth for native component selection; CI no longer rejects unrelated root configuration,
lockfile-only maintenance, development dependency updates, or titles based on a second inferred
component set. Documentation and tooling-only changes do not need release notes. The native
planner ignores commits whose files do not match a configured component path. A root-only change
therefore joins the next applicable release unless a real explanatory note in the affected
component is included with a releasable commit when immediate publication is intended. Review
root runtime and security updates for that intent; do not create markers for unaffected apps.

The existing required Documentation and configuration job validates the exact reviewed PR merge,
main push and merge-group ranges. Its release-candidate check runs only on manifest changes:
the first release must include all six reviewed initial version floors; later candidates must
have valid previous immutable tags, coordinated core versions, nondecreasing versions, and
change only corresponding changelogs, package version fields, local Cargo.lock versions and the
manifest. Release Please plans the component set, rather than a duplicate path classifier in CI.
The protected publication job still verifies bot provenance, exact merged SHA, successful CI,
protected tags, and the artifact promotion contract. This change does not permit direct release
writes or bypass any source, security, test, or artifact checks. Native merge-queue compatibility
still requires actual group-head CI and external required-check verification.

## First real candidate correction

The first hosted Release Please candidate excluded `shared-web` because the initially selected
bootstrap boundary was later than the last genuine shared-web runtime changes. The bootstrap now
starts immediately before the historical `feat(ui): redesign publishing with multi-image posts,
social login and brand v3.3` integration (#115, merge `4d5ccc66dd4aca5973e913d44062c9952f56a25c`).
That reviewed change includes existing shared-web APIs, utilities and validation, so it is legitimate
release history rather than a synthetic release-note or product change. No existing tags or published
versions are rewritten. The initial candidate remains blocked unless all six version floors agree.

## Local no-write evidence

The official engine 17.13.1 was run via its native `Manifest.fromManifest`/`buildPullRequests`
implementation, using its `LocalGitHub` adapter against disposable local git fixtures based on
`c7a211724c9d949fef532181c6edcd8ca49224fb`. A read-only release iterator returned no remote
releases, matching the verified initial repository state; subsequent release bookkeeping used
local fixture tags only. No PRs, GitHub releases, registry writes, or deployments were performed.
Both manifest files validate against the schemas distributed in that pinned version.

After applying a generated first candidate and simulated local tags, all scenarios independently
started from that fixture release:

| Fixture change | Actual Release Please candidates |
| --- | --- |
| Documentation only | None |
| Marketing fix | Marketing `0.2.29` only |
| Hub, links-core or media-dedup fix (each independently) | Four Rust entries at `0.1.1` |
| Shared web fix | Shared web `0.1.1`; Marketing `0.2.29` |
| Shared assets or root Cargo.lock only, without a component note | None (included when the affected component next releases) |
| Shared assets plus both release notes | Core `0.1.1` and Marketing `0.2.29` |
| Cargo.lock plus Hub release note | Core `0.1.1` only |
| pnpm lock plus both release notes | Core `0.1.1` and Marketing `0.2.29` |

The generated Cargo files retain `publish = false` and original dependency declarations. Root
Cargo.lock changes only the four local version entries, with the nonlocal package entries
unchanged. Marketing retains `workspace:*`. Using `skip-github-release` for the private Rust
crates without equivalent tags proposed a phantom `0.1.1` core release on a docs-only follow-up;
matching local bookkeeping tags removed that candidate. This is why the private components
must retain release/tag metadata, without publishing any packages.

## Protected release PR planning (C4a)

The Release Please workflow only opens or updates the manifest release PR. It invokes the pinned
official action with `skip-github-release: true`, so even a merged release PR cannot create tags
or publish artifacts during this checkpoint. Do not merge the first generated release PR before
C4b completes the release-intent gate and connects the verified artifact and promotion pipeline.

Planning is triggered by successful protected-main CI, Compose, mutation and stress workflows.
All four latest runs must be successful for the same current main SHA. Immediately before
requesting a GitHub App token, the protected job fetches the four workflow results again and
rechecks the main SHA; stale, incomplete or unsuccessful results do not request a token.
A manual run on main uses the same checks. The privileged job does not check out
or execute repository code or download artifacts. It obtains a time-limited, repository-scoped
GitHub App token from the main-only `release-control` environment, with only contents, issues and
pull requests write permissions. Component tags have separate creation and immutability rules;
creation is reserved to the private Profile Tailors Publisher App, installed only on this
repository, and updates/deletions cannot be bypassed. Planning and deployment-ref promotion
continue to use Dallay Bot. Publication alone requests the separate publisher token from the
protected `release-control` environment (`RELEASE_PUBLISHER_CLIENT_ID` and
`RELEASE_PUBLISHER_PRIVATE_KEY`), with contents, workflows and issues write and pull requests
read. Workflows write is required for tags targeting a reviewed release commit whose workflow
files differ from current main. Neither token is requested before the exact CI and candidate
checks; publication cannot fall back to the planning token.

The action can see a later main commit if main advances after the last check: no tag is created
at this stage, and the proposed PR must still pass review and its own CI. The publication
checkpoint must independently verify the exact release commit and its artifact inputs.

## Native release artifacts (C4b2)

The artifact workflow validates existing published component prerelease tags and four latest
main workflow results for their exact source commit. The coordinated core pair and internal
Rust tags must agree on version and commit; Marketing may build independently. An explicit
main-only dispatch supports bounded recovery; PR verification builds both native artifacts
without publishing. The Release Please dispatcher and registry publication remain a separate
activation checkpoint.

Native Linux AMD64 and ARM64 build both core images once per architecture through Bake,
export OCI archives with minimal provenance, load those exact archives, verify source,
version, architecture and non-root identity, and run the same isolated production smoke
used in Compose CI. The tested archives and SHA-256 files are uploaded to the run. A separate
read-only job verifies each archive and blob, native platform, version, revision and
attestation references, then assembles the two multi-architecture indexes without rebuilding
or changing their native image manifests. Marketing uses its exact source and version to
generate a verified static archive. No live credentials or provider sends are used.
Only later, after the exports are verified and the registry promotion contract is active,
may the workflow publish these immutable indexes. Publication is explicitly gated by the
repository opt-in and a protected main release dispatch. The registry job preflights both
GHCR version tags, refuses unknown registry state or any different existing digest, publishes
only missing indexes with preserved digests, and verifies both before promotion. It does not
write a mutable latest tag. Marketing uploads only missing release assets and downloads them
again to compare exact bytes; no existing asset is replaced. Partial publication can be
recovered only by rerunning the failed job with the same retained tested artifacts, not by
silently replacing an existing version with a new build.

## Next checkpoints and activation conditions

1. Use native component selection and verify version-only candidates, including merge queue;
   use explicit notes for shared runtime inputs requiring an immediate release. Maintain the
   existing CI, source, tag, and artifact validation before publication.
2. Build production artifacts on Linux for affected components; preserve digest and source SHA,
   generate evidence, and smoke-test the exact artifacts. A core release publishes both OCI images;
   no artifact publishing for bookkeeping tags. Marketing ships a distinct static artifact.
3. Rehearse private deployment with fresh backup, compatibility/health checks and restore proof.
   Coordinate migration once, drain incompatible old writers, and promote exact verified immutable
   digests. Follow the [hosting readiness checklist](pt-hub-readiness.md). Roll forward rather than
   restarting incompatible binaries or restoring stale data over new writes. Public exposure is
   outside this checkpoint.

References: [Release Please manifest design](https://github.com/googleapis/release-please/blob/v17.13.1/docs/manifest-releaser.md),
[Release Please action outputs](https://github.com/googleapis/release-please-action/tree/v5.0.4),
[GitHub required checks](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks).
