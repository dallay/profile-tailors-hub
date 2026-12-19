---
name: pinned-tag
description: Use when resolving GitHub Actions tags to immutable commit SHAs, addressing unpinned-action alerts, or reviewing workflow action references.
---

# Pinning GitHub Action Tags

Pin GitHub Action references to full commit SHAs, and keep the original version tag in a comment.
  **Why**: A tag can move after review; the SHA keeps the reference immutable. The version comment
  lets maintainers review and update the pin.
  Enforced by: cargo test · conventions::github_actions_are_pinned_to_commit_shas

## Resolve a Tag

Confirm the repository and exact tag first. Query the remote refs and prefer the peeled commit ref
for an annotated tag. Use the tag ref itself only when it is lightweight:

```sh
repo='https://github.com/actions/checkout.git'
tag='v4.2.2'
git ls-remote --tags "$repo" "refs/tags/$tag" "refs/tags/$tag^{}" |
  awk -v ref="refs/tags/$tag" '
    $2 == ref { tag = $1 }
    $2 == ref "^{}" { peeled = $1 }
    END { if (peeled || tag) print (peeled ? peeled : tag) }
  '
```

Check that the result is a full 40-character hexadecimal commit SHA and that it belongs to the
expected repository and tag before editing a workflow. If the tag is absent or the result is
ambiguous, stop and report the evidence; do not guess a SHA or substitute a nearby release.

## Update a Workflow

Replace only the selected reference and preserve the workflow's inputs and behavior:

```yaml
uses: actions/checkout@<full-40-character-sha> # v4.2.2
```

Do not silently update unrelated actions, change permissions, or create commits. Pinning may make
updates less automatic, so preserve the version comment and use the repository's normal review
process for future updates.

## Verify

- Confirm the changed `uses:` reference contains the full SHA and a matching version comment.
- Confirm the SHA resolves from the expected action repository; do not rely on a tag name as proof
  of the SHA.
- Review the workflow diff to ensure inputs, job behavior, and permissions did not change
  unintentionally.
- Run the relevant workflow checks. In this repository, the CI workflow runs Rust formatting,
  Clippy, tests, and frontend checks; select checks based on the changed files and report any that
  could not run.

For private repositories or non-standard tags, credentials or repository-specific verification may
be required. Do not expose credentials in commands, logs, or generated files.