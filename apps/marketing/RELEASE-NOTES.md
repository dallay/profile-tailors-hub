# Marketing release input notes

When a release-relevant input outside `apps/marketing/` changes, record the affected behavior
and reason here in the same conventional-commit PR unless the Release Please workspace rules
already attribute it to marketing. This is a release-intent record, not the generated
`CHANGELOG.md`. See [Release versioning](../../docs/architecture/release-versioning.md).

- The workspace now allows the installed Vite version for Codecov's plugin through pnpm peer
  dependency rules, so Renovate can parse the configuration without rewriting the plugin's
  published peer range in the lockfile.
