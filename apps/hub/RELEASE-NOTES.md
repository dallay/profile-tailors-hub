# Hub release input notes

When a release-relevant input outside `apps/hub/` changes, record the affected behavior and
reason here in the same conventional-commit PR unless the Release Please workspace rules already
attribute it to the core release. This is a release-intent record, not the generated
`CHANGELOG.md`. See [Release versioning](../../docs/architecture/release-versioning.md).

- Native Hub and Redirect release images carry the exact component version and source revision;
  the release artifact itself is smoke-tested before publication.
- The newsletter domain deletion guard now uses a bounded existence query (merged with #199).
- Shared pnpm inputs now express Codecov's Vite compatibility through peer dependency rules,
  keeping the workspace configuration readable by Renovate and the published peer range intact.
