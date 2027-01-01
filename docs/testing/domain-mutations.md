# Domain mutation tests

The first campaign asks whether library tests catch changes to registration mode,
password limits, owner authorization, confirmed deletion and invitation acceptance.
It does not measure overall repository mutation coverage or exercise the database.
Invite recipient and credential verification in adapters still rely on integration tests.

Use the same pinned tool as CI:

```sh
cargo install cargo-mutants --version 27.1.0 --locked
cargo mutants --list
cargo mutants --jobs 1
```

Pull requests use the critical scope. From Actions → Domain mutation tests →
Run workflow, choose `full` to test every generated mutant in both domain modules,
without the critical function allowlist. Locally, the equivalent is:

```sh
cargo mutants --jobs 1 --no-config \
  --file apps/hub/src/identity/domain.rs --file apps/hub/src/workspaces/domain.rs \
  --cargo-arg=--lib --cargo-arg=--locked
```

The full run can expose surviving mutants beyond the critical baseline. Both
scopes keep the tool's exit status and upload reports; neither treats survivors
as success.

The local invocation uses a scratch copy. CI uses an isolated checkout with
`--in-place` to reuse dependency builds. Do not use that option on working files
you are editing. The unmutated library suite must pass before testing mutants.

Open the workflow artifact to see the exact plan, outcomes and per-mutant logs.
A missed mutant fails the workflow: check the diff and add an outcome assertion
for an observable business rule. A timeout is not evidence that an assertion caught
a bug. If a surviving mutant is equivalent, document the reason in review before
making any narrow exclusion. Avoid filtering a rule merely to make CI green.

See the [cargo-mutants exit code reference](https://mutants.rs/exit-codes.html).
