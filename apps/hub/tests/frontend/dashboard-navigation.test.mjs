import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { parse } from '@vue/compiler-sfc';

function source(path) {
    const file = readFileSync(new URL(path, import.meta.url), 'utf8');
    assert.deepEqual(parse(file).errors, []);
    return file;
}

test('sidebar links point to real workspace and account actions', () => {
    const navigation = source('../../resources/js/components/dashboard/DashboardSidebar.vue');
    const switcher = source('../../resources/js/components/dashboard/WorkspaceSwitcher.vue');
    assert.match(switcher, /t\('Switch workspace', 'Cambiar de espacio'\)/);
    assert.match(switcher, /isMobile \? 'bottom' : 'right'/);
    assert.match(navigation, /t\('Open account menu', 'Abrir menú de cuenta'\)/);
    assert.match(navigation, /href="\/workspaces"/);
    assert.match(navigation, /router\.post\('\/logout'\)/);
    assert.doesNotMatch(navigation, /Acme Inc\.|m@example\.com|Quick Create|Billing/);
});

test('dashboard stays usable in narrow and desktop viewports', () => {
    const dashboard = source('../../resources/js/pages/Dashboard.vue');
    const shell = source('../../resources/js/pages/Workspaces/WorkspaceShell.vue');
    assert.match(shell, /SidebarProvider/);
    assert.match(shell, /:aria-label="t\('Toggle navigation', 'Alternar navegación'\)"/);
    assert.match(dashboard, /:aria-label="t\('Workspace metrics', 'Métricas del espacio'\)"/);
});

test('error page translates common failures and uses shared theme colors', () => {
    const error = source('../../resources/js/pages/Error.vue');
    assert.match(error, /The page you requested could not be found\./);
    assert.match(error, /No se encontró la página que solicitaste\./);
    assert.match(error, /bg-background.*text-foreground/);
});
