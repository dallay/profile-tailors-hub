/**
 * Where an Inertia page lives, relative to `resources/js`. A module's page is named
 * `<module>/<Page>` and lives in `modules/<module>/presentation/pages/`; the root view in
 * `resources/views/app.html` maps names the same way to preload the page.
 */
export function pagePath(name: string) {
    const [module, ...rest] = name.split('/');
    return rest.length && /^[a-z][a-z-]*$/.test(module)
        ? `modules/${module}/presentation/pages/${rest.join('/')}.vue`
        : `pages/${name}.vue`;
}
