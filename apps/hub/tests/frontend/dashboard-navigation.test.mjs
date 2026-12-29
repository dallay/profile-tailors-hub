import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { parse } from '@vue/compiler-sfc';

function source(path) {
    const file = readFileSync(new URL(path, import.meta.url), 'utf8');
    if (path.endsWith('.vue')) assert.deepEqual(parse(file).errors, []);
    return file;
}

const applicationNavigation = await import('../../resources/js/lib/application-navigation.ts').catch(() => ({}));
const publishingDeliveryTarget = await import('../../resources/js/features/social/domain/delivery-target.ts');

test('workspace settings use the product rail and platform controls stay account scoped', () => {
    const navigation = source('../../resources/js/components/dashboard/DashboardSidebar.vue');
    const rail = source('../../resources/js/components/dashboard/ProductRail.vue');
    const switcher = source('../../resources/js/components/dashboard/WorkspaceSwitcher.vue');
    assert.match(rail, /productRailItems\(page\.props\.activeWorkspace\?\.id\)/);
    assert.equal(
        applicationNavigation.productRailItems(42).find(({ id }) => id === 'settings')?.href,
        '/workspaces/42',
    );
    assert.match(switcher, /t\('Switch workspace', 'Cambiar de espacio'\)/);
    assert.match(switcher, /isMobile \? 'bottom' : 'right'/);
    assert.match(navigation, /t\('Open account menu', 'Abrir menú de cuenta'\)/);
    assert.match(navigation, /platformAdminNavigationItem\(page\.props\.platformAdmin === true\)/);
    assert.match(navigation, /v-if="platformAdminItem"/);
    assert.equal(applicationNavigation.platformAdminNavigationItem(false), undefined);
    assert.equal(applicationNavigation.platformAdminNavigationItem(true)?.href, '/platform');
    assert.match(navigation, /router\.post\('\/logout'\)/);
    assert.doesNotMatch(navigation, /Acme Inc\.|m@example\.com|Quick Create|Billing/);
});

test('dashboard exposes responsive product sections with accessible headings', () => {
    const dashboard = source('../../resources/js/pages/Dashboard.vue');
    const shell = source('../../resources/js/pages/Workspaces/WorkspaceShell.vue');
    assert.match(shell, /SidebarProvider/);
    assert.match(shell, /:aria-label="t\('Toggle navigation', 'Alternar navegación'\)"/);
    assert.match(dashboard, /id="quick-actions-title"/);
    assert.match(dashboard, /id="workspace-metrics-title"/);
    assert.match(dashboard, /@lg\/main:grid-cols-2/);
    assert.match(dashboard, /<CardTitle as="h2">/);
});

test('workspace shell separates the product rail from contextual navigation', () => {
    const shell = source('../../resources/js/pages/Workspaces/WorkspaceShell.vue');
    const sidebar = source('../../resources/js/components/dashboard/DashboardSidebar.vue');
    assert.match(shell, /import ProductRail/);
    assert.match(shell, /<ProductRail\s*\/>/);
    assert.match(sidebar, /contextNavigation\(/);
    assert.match(sidebar, /isContextItemActive\(/);
    assert.match(sidebar, /v-for="group in groups"/);
});

test('Social and Newsletters side navigation stays synced with supported URL state', () => {
    const publishing = source('../../resources/js/features/social/pages/Publishing.vue');
    const publishingView = source('../../resources/js/features/social/composables/usePublishingView.ts');
    const newsletters = source('../../resources/js/components/newsletters/workspace.ts');
    assert.match(publishing, /WorkspaceShell :title="pageTitle"/);
    assert.match(publishing, /usePublishingView\(/);
    assert.match(publishingView, /publishingViewFromUrl\(page\.url\)/);
    assert.match(publishingView, /watch\(\s*\(\) => page\.url/);
    // The active tab is derived from the URL on every visit, so it cannot drift from the sidebar.
    assert.match(newsletters, /computed\(\(\) => newsletterTabFromUrl\(page\.url\)\)/);
});

test('Publishing refreshes and submits the current delivery target', async () => {
    const navigation = source('../../resources/js/features/social/composables/usePublishingNavigation.ts');
    const composer = source('../../resources/js/features/social/composables/usePostComposer.ts');
    assert.match(navigation, /refreshPublishingData\(\(options\) => router\.reload\(options\)\)/);
    assert.match(
        composer,
        /submitPublishingRequest\(\s*\(payload\) => post\([\s\S]*?payload,\s*props\.csrfToken\),\s*data,\s*props\.deliveryTarget,?\s*\)/,
    );

    const reloads = [];
    publishingDeliveryTarget.refreshPublishingData((options) => reloads.push(options));
    assert.deepEqual(reloads, [
        {
            only: [
                'posts',
                'nextCursor',
                'postCounts',
                'calendar',
                'heldSlots',
                'connected',
                'driver',
                'deliveryTarget',
                'accounts',
                'accountShares',
                'channels',
            ],
        },
    ]);

    const requests = [];
    let deliveryTarget = 'wiremock';
    const send = async (data) => requests.push(data);
    const data = { action: 'publish', body: 'Test post', zone: 'UTC', request_key: 'test', driver: 'linkedin' };
    await publishingDeliveryTarget.submitPublishingRequest(send, data, deliveryTarget);
    deliveryTarget = 'live';
    await publishingDeliveryTarget.submitPublishingRequest(send, data, deliveryTarget);

    assert.deepEqual(
        requests.map(({ expected_delivery_target }) => expected_delivery_target),
        ['wiremock', 'live'],
    );
});

test('error page translates common failures and uses shared theme colors', () => {
    const error = source('../../resources/js/pages/Error.vue');
    assert.match(error, /The page you requested could not be found\./);
    assert.match(error, /No se encontró la página que solicitaste\./);
    assert.match(error, /bg-background.*text-foreground/);
});
