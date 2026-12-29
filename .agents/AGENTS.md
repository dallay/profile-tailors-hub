# Instructions

<!-- agentsync:agent-config-layout:start -->

## Agent config layout

`.agents/` is the canonical source for shared instructions, skills, and commands in this project.

- Instructions: `.agents/AGENTS.md` is the canonical instructions file, and these `symlink` targets
  reflect it directly in `CLAUDE.md`, `.github/copilot-instructions.md`, `GEMINI.md`, `AGENTS.md`,
  `AGENTS.md`.

- Skills: `.agents/skills/` is the canonical skills directory.
    - `.claude/skills` reflects `.agents/skills/` directly because this target uses `symlink`.
    - `.codex/skills` reflects `.agents/skills/` directly because this target uses `symlink`.
    - `.gemini/skills` reflects `.agents/skills/` directly because this target uses `symlink`.
    - `.opencode/skills` reflects `.agents/skills/` directly because this target uses `symlink`.

- Commands: `.agents/commands/` is the canonical commands directory, `agentsync apply` populates
  command entries into `.claude/commands`, `.gemini/commands`, `.opencode/command`,
  `.zcode/commands`, and `agentsync status` validates those destinations as managed container
  directories rather than requiring the destination path itself to be a symlink.

<!-- agentsync:agent-config-layout:end -->

# Instructions from AGENTS.md

# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + Vue 3 + TypeScript + Tailwind
frontend that uses shadcn-vue components.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing,
  and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `resources/js/pages/` — Inertia Vue single-file page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

The Laravel paths above are relative to `apps/hub/`. The standalone redirect and marketing
projects are under `apps/links-redirect/` and `apps/marketing/`; reusable code stays in
`crates/` and `shared/`. Run app-specific CLIs from their app directories.

## Commands

- Run tests with a disposable PostgreSQL `TEST_DATABASE_URL`: `just test-rust` or `make test-rust`
  (targeted run: `sh scripts/test-rust.sh cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`,
  `laravel migrate`) from `apps/hub`, or `pnpm hub <command>` from the workspace root
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `pnpm types:check`
- Lint/format frontend: `pnpm check` / `pnpm check:fix`
- Build frontend assets: `pnpm build` (or `pnpm build:ssr` for SSR)
- Check dependency cooldown alignment: `python3 .github/scripts/check-dependency-cooldowns.py`

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or
  other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact
  Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be
  disciplined about creating new folders—organize cleanly by domain, keep a model's factory and
  policy in the same file as the model, and group small sets of events or listeners together rather
  than splitting every type into its own file. **Why**: Each domain keeps its code in one place, so
  the structure stays checkable instead of
  depending on reviewer memory.
  Enforced by: cargo test · conventions::policies_and_factories_live_in_model_files
  Enforced by: cargo test · conventions::no_catch_all_helper_common_or_utils_modules
- Keep handlers lean and resource-oriented, using standard CRUD actions. When an operation doesn't
  fit those verbs, create a focused sub-resource handler module rather than adding custom verb
  functions to an existing resource. **Why**: One verb per operation keeps a resource module short
  and makes its routes obvious.
  Enforced by: cargo test · conventions::handler_modules_expose_only_crud_verbs
- Keep `shared/web/` framework-agnostic: no Vue, Inertia, or `@/` imports, and validate with Zod. **Why**: The package
  is consumed by the app and by other surfaces, so it cannot depend on the app
  framework.
  Enforced by: node --test · conventions::shared_web_stays_framework_agnostic
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and
  shallow structure over layers of indirection (no speculative repositories or abstract wrappers).
  Use comments sparingly—only for a non-obvious _why_, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`,
  `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs,
  listeners, and scheduled logic directly in their own test files. Verify changes with real tests
  rather than throwaway scripts, and do not test framework behavior itself.

## Database and architecture review gate

Before submitting changes to schemas, data access, authorization, workers or architecture, follow the
[database and architecture quality gate](../CONTRIBUTING.md#database-and-architecture-quality-gate).
Correct verified regressions before further feature work in the affected bounded context. Run the
applicable real PostgreSQL, negative and concurrency tests; show measured query and rollout evidence
where applicable, and justify the simplest appropriate design. Ask an independent reviewer or the
repository owner to evaluate the evidence; do not self-approve or treat green CI alone as proof.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `rust` — Rust language correctness, safety, and Cargo changes that are not specific to Laravel for
  Rust.
- `pinned-tag` — Resolving GitHub Action tags to full commit SHAs and pinning workflow references.
- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure,
  resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema
  builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`),
  authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and
  permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking
  subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + Vue 3 + TypeScript pages, forms, shared props, and Vite
  Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable
  changes from the bundled `docs/upgrade.md`.
