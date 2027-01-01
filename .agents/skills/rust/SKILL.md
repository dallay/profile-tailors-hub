---
name: rust
description: Use when reviewing Rust language correctness, ownership, error handling, concurrency, unsafe code, or Cargo changes beyond Laravel for Rust framework APIs.
---

# Rust Engineering

Use this skill for Rust language and toolchain concerns. For Laravel for Rust APIs, application
structure, and framework-specific tests, use `writing-laravel-rust-apps` and consult the
documentation bundled with the installed `laravel-rust` version.

## Correctness and Safety

- Prefer clear ownership and borrowing over unnecessary cloning, shared mutable state, or
  lifetime-heavy abstractions.
- Return typed errors with `Result` for recoverable failures. Do not panic on user input, missing
  records, or external service failures.
- Keep `unsafe` out of first-party code unless a safe API cannot meet a demonstrated need. Isolate
  each unsafe operation, document its safety requirements, and test the surrounding contract.
  Enforced by: rustc · unsafe_code
  Enforced by: clippy · undocumented_unsafe_blocks
- Use established crates for security-sensitive primitives. Do not implement cryptography or weaken
  compiler and lint checks to make code pass.
- Validate and bound external input. Do not log secrets, credentials, or private user data; avoid
  placing secrets in queued payloads or fixtures.
- Keep asynchronous work bounded and avoid holding locks or database transactions across unrelated
  network I/O.

## Workspace Crates

- Crates under `crates/` read neither the environment nor the system clock. **Why**: The application reads configuration
  through `src/config/` and the time through
  `laravel::now()` so tests can travel in time; a crate that reads the environment or the clock on
  its own breaks that contract.
  Enforced by: cargo test · conventions::crates_do_not_read_environment_or_clock

## Cargo and Dependencies

- Follow the repository's Rust edition, minimum toolchain, dependency versions, and sibling code
  patterns; inspect `Cargo.toml` before proposing a change.
- Keep `Cargo.lock` in sync when dependency resolution changes. Review new dependencies and relevant
  RustSec advisories; report if the required audit tooling is unavailable rather than suppressing
  findings.
- Do not add broad lint allowances or skip CI checks to hide warnings. Fix the cause or explain a
  narrowly scoped exception.

## Verification

Run checks that match the changed Rust surface:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

For application behavior, add or update focused tests. Cover failure and authorization paths when
relevant, use fakes for external services, and keep tests deterministic. Run database-backed tests
only with the project's configured test database. A local pass does not prove CI or deployment
passed.
