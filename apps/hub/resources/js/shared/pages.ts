/**
 * Where an Inertia page lives, relative to `resources/js`. A feature's page is named
 * `<feature>/<Page>` and lives in `features/<feature>/pages/`; the root view in
 * `resources/views/app.html` maps names the same way to preload the page.
 */
export function pagePath(name: string) {
    const [feature, ...rest] = name.split('/');
    return rest.length && /^[a-z][a-z-]*$/.test(feature)
        ? `features/${feature}/pages/${rest.join('/')}.vue`
        : `pages/${name}.vue`;
}
