# Frontend modules: screaming architecture in layers

**Status:** Phase 1 is implemented: `features/` became `modules/`, each module is split into
layers, and the layer rules are checked by tests. Phases 2 and 3 are planned.
**Scope:** the hub's Vue and TypeScript code under `apps/hub/resources/js`.

## Context

The frontend was grouped by business domain under `features/<domain>/`, with the folders
`pages/`, `components/`, `composables/`, `domain/` and `i18n/`. That layout already said what the
product does, but it did not say what each folder may depend on:

- `domain/` was meant to be framework-free, yet nothing checked that.
- Composables, components and server calls could import one another in any direction.
- The name `features` described a delivery increment rather than a lasting part of the system.

64 files still live outside any domain, in `pages/`, `components/` (outside `components/ui/`) and
`lib/`.

## Decision

Frontend code by business domain lives in `resources/js/modules/<module>/`. Every module uses the
same layers, and dependencies point inward.

```text
resources/js/
  modules/<module>/
    domain/           plain TypeScript: types, rules, value objects and ports (interfaces)
    application/      composables and use cases: they coordinate the domain through its ports
    infrastructure/   adapters: server requests, Inertia, browser storage, third-party libraries
    presentation/
      pages/          Inertia pages, rendered as `<module>/<Page>`
      components/     the module's components, small and reusable within the module
      i18n/           `<locale>.json`, the module's message namespace
  shared/             what several modules use, following the same layers
  components/ui/      shadcn-vue primitives, the raw material of the design system
```

| Layer | May import | Must not import |
| --- | --- | --- |
| `domain` | its own module's domain | Vue, Inertia, vue-i18n, browser APIs, any package, any other layer |
| `application` | domain | infrastructure, presentation |
| `infrastructure` | domain, application | presentation |
| `presentation` | every layer of its module | |

- **Modules don't import each other.** What two modules need moves to `shared/`.
- **Presentation is separate from infrastructure.** Both are adapters, but one faces the user and
  the other faces the server, the browser and libraries. Keeping them apart stops components from
  mixing with HTTP clients.
- **Server calls live in infrastructure.** A raw `fetch()` goes in an `infrastructure/`
  adapter, not in a component or composable; the files that predate the rule are a baseline that
  only shrinks.
  Enforced by: node --test · conventions::server_calls_live_in_infrastructure
- **Third-party libraries stay out of the domain.** A library belongs behind an adapter in
  infrastructure. The test keeps an explicit list of exceptions that may only shrink. Today it has
  one entry: `@internationalized/date` in `social/domain/calendar.ts`, because the calendar math
  runs on the same date values the calendar components use.
- **Each layer has its own tests.**
    - Domain: `node --test`, with no Vue and no browser.
    - Application: fake ports.
    - Presentation: component tests.

  Tests live in `apps/hub/tests/frontend/` today; moving them next to their layer is part of
  phase 2.

### Why "modules"

`modules` names a lasting part of the product. It matches the reference layout in
`dallay/profiletailors.com` (`apps/web/app/src/modules`) and the backend's domain modules
(`src/ideas`, `src/publishing`, …).

- `domains` was considered. It reads well, but it clashes with the `domain/` layer inside each
  module.
- `contexts` was considered. It suits DDD bounded contexts, but it is less familiar to frontend
  contributors.

## Enforcement

`apps/hub/tests/frontend/i18n-and-modules.test.mjs` checks:

| Test | Rule |
| --- | --- |
| `conventions::modules_hold_only_their_layers` | A module holds only the four layers, and `presentation/` holds only `pages/`, `components/` and `i18n/`. |
| `conventions::modules_do_not_import_each_other` | A module never imports another module. |
| `conventions::layers_depend_only_inward` | A layer never imports a layer further out in its own module, and an application file imports no legacy `lib/`, `components/` or `pages/` code beyond its baseline. |
| `conventions::domain_stays_plain_typescript` | Domain files are `.ts` and import no package and nothing outside their module, except the listed exceptions. |
| `conventions::domain_package_exceptions_still_apply` | An exception is removed once its file stops needing it. |
| `conventions::code_shared_by_two_modules_lives_in_shared` | A legacy file that two modules import moves to `shared/`; the current ones are baselined and the list only shrinks. |

`apps/hub/tests/frontend/conventions.test.mjs` also checks
`conventions::new_code_stays_out_of_legacy_folders`: the files in `pages/`, `components/` and `lib/`
are frozen in `apps/hub/tests/frontend/baselines/legacy-folders.mjs`, so a new file there fails and
a file that moves out must leave the list.

Page resolution (`shared/pages.ts`, `app.ts` and `resources/views/app.html`) and message loading
(`shared/i18n`) read the new paths.

## Phases

1. **Done.** Rename `features/` to `modules/` and map the folders onto layers:
   - `composables/` becomes `application/`;
   - `pages/`, `components/` and `i18n/` become `presentation/`;
   - `domain/` stays `domain/`.

   Add the layer tests and this document. No logic changes.
2. **One module per pull request**, starting with `social` and `ideas`:
   - move server calls (`lib/workspace-requests`, the Inertia router) behind infrastructure
     adapters that implement ports declared in the domain;
   - move the module's tests next to its layers;
   - retire the domain package exception.
3. **Drain the legacy folders.** Move `pages/`, `components/` and `lib/` code into modules or
   `shared/` as each domain is reworked, until only `components/ui/` and `shared/` remain outside
   `modules/`.

## Consequences

- The folder tree says both what the product does and what each file may depend on.
- Domain rules can be tested without mounting Vue or faking a browser.
- Until phase 2, some application composables still reach the server through `lib/`, outside any
  module. `conventions::layers_depend_only_inward` lists them in
  `APPLICATION_LEGACY_IMPORT_BASELINE`, which only shrinks: a new import fails. Each phase 2 pull
  request removes the entries for one module.
