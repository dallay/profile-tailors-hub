---
name: inertia-frontend
description: Builds Inertia v3, Vue 3, TypeScript, Tailwind, and shadcn-vue frontend pages and forms in a Laravel for Rust application. Use when creating or editing files under resources/js/, resources/css/, resources/views/, or wiring Inertia responses and shared props.
---

# Inertia Frontend (Vue 3 + TypeScript + Vite Plus)

Consult `<docs>/inertia.md` (via
`node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs`) for Laravel for Rust's
server-side Inertia integration (rendering, deferred/live props, flash data, error pages, SSR, and
testing). For client-side Inertia v3 APIs (`@inertiajs/vue3`, `<Form>`, `useForm`, persistent
layouts, manual visits, scroll management), consult the official Inertia docs
at https://inertiajs.com/docs/v3—just note that server-side examples there are written in Laravel
PHP, so always check the installed `<docs>/inertia.md` for the Rust API.

## Layout

- `resources/js/app.ts` — Inertia client entry point.
- `resources/js/pages/` — Page components matching `inertia::render("Posts/Index", ...)` →
  `resources/js/pages/Posts/Index.vue`.
- `resources/js/pages/Error.vue` — Custom Inertia error page.
- `resources/views/app.html` — Root HTML template.
- `resources/css/app.css` — Tailwind CSS v4 entry point.
- `src/http/middleware/handle_inertia_requests.rs` — Shared props, root view, error page, and asset
  versioning.

Put reusable components in `resources/js/components/`, layouts in `resources/js/layouts/`, and
shared types in `resources/js/types/`. Keep types used by only one page in the page file.

## Backend-to-Frontend Conventions

- Render pages from `web` routes using `inertia::render("Resource/Page", props! { ... })`. Inertia
  routes must run `HandleInertiaRequests` (registered on the `web` middleware group in
  `src/app.rs`).
- Pass only the props the page needs—avoid dumping sensitive columns (like password hashes or
  tokens) into serialized props.
- Use `HandleInertiaRequests::share` for shared props, such as an authenticated user summary or the
  app name.
- For a one-time message after a form submission, call `inertia::flash` before returning the
  redirect. Read the message from `usePage().flash` and check its type before rendering it, for
  example with `typeof toast === 'string'`.
- The starter's `props.status` comes from session flash, such as a notice set with `Redirect::with`
  before Inertia middleware runs. See `inertia.md#expired-pages` in the installed docs for that
  pattern.
- Return `redirect!(...)` or `Redirect::to(...)` after `POST`/`PUT`/`PATCH`/`DELETE` handlers so
  Inertia follows the redirect cleanly. Validation errors automatically redirect back with errors
  attached to the form.

## Vue, Inertia v3 & Tailwind v4 Conventions

- Type page props with `defineProps` to match the Rust `props! { ... }` payload. **Why**: The page contract comes from
  the Rust payload, so an untyped prop drifts from it.
  Enforced by: node --test · conventions::pages_type_their_props
- Use Inertia's `<Link>` component from `@inertiajs/vue3` for internal links. **Why**: A raw `<a>` tag drops client-side
  navigation and the Inertia partial reloads.
  Enforced by: node --test · conventions::internal_links_use_inertia_link
- Use Inertia's `<Form>` component from `@inertiajs/vue3` for form submissions; reach for `useForm`
  only when you need programmatic control. **Why**: `<Form>` handles CSRF, validation errors, `processing`, and resets
  cleanly, and a raw
  `<form>` submits without Inertia.
  Enforced by: node --test · conventions::forms_use_inertia_form
- Use shadcn-vue components from `resources/js/components/ui/` before building equivalent controls
  by hand. Follow the project alias in `components.json` and the shadcn-vue component composition
  rules.
  Enforced by: node --test · conventions::use_ui_components_instead_of_raw_controls
- Always handle the initial `undefined` state with a loading or skeleton state when rendering
  deferred props.
- Configure Tailwind CSS v4 theme tokens in `resources/css/app.css`; prefer `gap-*` over margins
  for spacing between siblings, and match existing `dark:` variants if the app supports dark mode. **Why**: Tailwind v4
  configures theme tokens in CSS, so a config file and v3 utilities no longer
  apply.
  Enforced by: node --test · conventions::tailwind_v4_tokens_only
- If SSR is enabled, keep initial server and client renders identical—pass timestamps, locale, or
  random values from Rust props, or initialize browser-only state inside `useEffect`.
- If frontend changes aren't appearing or you hit a Vite manifest error, run `pnpm build` (or
  ensure `pnpm dev` is running).

## Verification Commands

```sh
pnpm types:check   # TypeScript and Vue typecheck (vue-tsc --noEmit)
pnpm check         # Vite Plus lint/format check
pnpm build         # Production frontend build
pnpm build:ssr     # Production client + SSR build
```
