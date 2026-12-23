# Contributing to Profile Tailors Hub

Read the [Code of Conduct](CODE_OF_CONDUCT.md) and check existing issues and pull
requests before starting. Open bugs and proposals in this repository so they can
enter triage; report vulnerabilities privately as described in the
[Security Policy](SECURITY.md).

## Local development

Follow the [setup guide](README.md#get-started). Install the project's
Git hooks with `pnpm hooks:install` after installing dependencies. For Rust
integration tests and the pre-push hook, set `TEST_DATABASE_URL` to a disposable
PostgreSQL database, never to development or production data.

For documentation and workflow changes, install `yamllint==1.37.1`,
`actionlint@1.7.12` (`go install github.com/rhysd/actionlint/cmd/actionlint@v1.7.12`),
and `lychee@0.23.0` (`cargo install lychee --version 0.23.0 --locked`). Run
`pnpm lint:markdown`, `pnpm lint:links`, `pnpm lint:yaml`, and `pnpm lint:actions`
as applicable.

Run the checks relevant to your change. For Rust, use `cargo fmt --all -- --check`,
`cargo clippy --all-targets -- -D warnings`, and
`DATABASE_URL="$TEST_DATABASE_URL" cargo test`. For the frontend, use `pnpm test`
and `pnpm run types:check`. Run `pnpm test:e2e` for user-facing flows affected by
the change.

## Pull requests

- Keep the change focused; link the related issue and document relevant trade-offs.
- Keep business rules in the domain or application layer, independent of framework
  and persistence details. See the [architecture docs](docs/architecture/).
- Include before/after evidence and validation results. Use inline screenshots or
  video for UI work; use a test, flow diagram, or observable result for backend work.
- Never commit secrets, customer data, or sensitive screenshots. Keep required
  checks intact and address review feedback before requesting merge.
