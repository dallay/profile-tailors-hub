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

Subagents live in `.agents/agents/` (the Playwright Test planner, generator and healer), and
`agentsync apply` links each one into `.claude/agents`. Declare MCP servers in
`.agents/agentsync.toml`, never by editing the generated `.mcp.json`: `npx playwright init-agents`
rewrites that file, so move its agents into `.agents/agents/` afterwards and run
`agentsync apply --rebase-mcp-journal`.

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
- `resources/js/modules/<module>/` — Frontend code by business domain (`auth`, `social`, `ideas`,
  …), in layers: `domain/` (plain TypeScript rules and types), `application/` (composables and use
  cases), `infrastructure/` (adapters to the server, browser and libraries) and `presentation/`
  (`pages/`, rendered as `<module>/<Page>`, `components/` and `i18n/<locale>.json`). See
  `docs/architecture/frontend-modules.md`.
- `resources/js/shared/` — Frontend code every domain uses: i18n setup, page resolution. UI
  primitives stay in `resources/js/components/ui/` (shadcn-vue).
  Enforced by: node --test · conventions::ui_primitives_stay_in_components_ui
- `resources/js/pages/`, `components/`, `lib/` — Code not yet moved into a module. Move a domain
  whole when you rework it; don't add new domain code here.
  Enforced by: node --test · conventions::new_code_stays_out_of_legacy_folders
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
- Run frontend tests across all workspace packages (hub, marketing, and shared-web):
  `pnpm run test:workspace` (or `just test-frontend` / `make test-frontend`; hub-only: `pnpm test`)
- Typecheck frontend (hub and marketing): `pnpm types:check` (targeted marketing check: `pnpm --filter marketing check`)
- Lint/format frontend: `pnpm check` / `pnpm check:fix`
- Build frontend assets: `pnpm build` (or `pnpm build:ssr` for SSR)
- Run domain mutation tests (configured in `.cargo/mutants.toml`): `cargo mutants --list` to preview
  the critical scope, `cargo mutants --in-place` to execute it
- Lint YAML and GitHub Actions workflows: `pnpm lint:yaml` and `pnpm lint:actions` (or
  `just lint-yaml` / `just lint-actions`)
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
- Put frontend code in its domain's `modules/<module>/` folder, in the layers `domain/`,
  `application/`, `infrastructure/` and `presentation/` (`pages/`, `components/`, `i18n/`).
  Dependencies point inward: domain imports nothing from the app or any package, application uses
  only domain, and presentation may use all three. A module never imports another module; what two
  modules share moves to `shared/`. **Why**: The folder tree says what the product does, a domain
  can change without touching the others, and its rules stay testable without Vue or a browser.
  Enforced by: node --test · conventions::modules_hold_only_their_layers
  Enforced by: node --test · conventions::modules_do_not_import_each_other
  Enforced by: node --test · conventions::layers_depend_only_inward
  Enforced by: node --test · conventions::domain_stays_plain_typescript
  Enforced by: node --test · conventions::code_shared_by_two_modules_lives_in_shared
- Write user-facing copy as vue-i18n keys (`t('auth.login.forgotPassword')`) in the module's
  `presentation/i18n/<locale>.json`, one file per locale with the same keys. Never add inline
  `t('English', 'Español')` copy; the files that still have it may only lose it. Adding a language
  means a `<locale>.json` beside each message file, the code in `shared/i18n/locales.ts`, and the
  same list in `resources/views/app.html`. **Why**: Translators work in one file per language, and
  a missing translation fails the build instead of reaching a reader. Show request errors through
  the translated helpers (`lib/request-errors.ts`), never the English `message()` of
  `lib/workspace-requests`.
  Enforced by: node --test · conventions::every_locale_has_the_same_message_keys
  Enforced by: node --test · conventions::message_keys_used_in_code_exist
  Enforced by: node --test · conventions::no_legacy_inline_translations
  Enforced by: node --test · conventions::root_view_ships_the_same_locales
  Enforced by: node --test · conventions::request_errors_are_translated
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
