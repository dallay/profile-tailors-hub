import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { parse } from '@vue/compiler-sfc';

const source = readFileSync(new URL('../../resources/js/pages/PlatformAdmin.vue', import.meta.url), 'utf8');

test('platform admin shows the waitlist marketing request, not a consent', () => {
    assert.deepEqual(parse(source).errors, []);

    assert.match(source, /marketing_requested: boolean;/);
    assert.match(source, /requested_at: number;/);
    assert.doesNotMatch(source, /marketing_consent/);
    assert.doesNotMatch(source, /consented_at/);
    assert.match(source, /t\('platform-admin\.waitlist\.marketingRequest'\)/);
});

test('a workspace follows everyone until it has a value of its own', async () => {
    const { workspaceState } = await import('../../resources/js/modules/platform-admin/domain/feature-switches.ts');
    const workspace = { id: 'w', name: 'Beta', switches: { ideas: true, links: false } };

    assert.equal(workspaceState(workspace, 'ideas'), 'enabled');
    assert.equal(workspaceState(workspace, 'links'), 'disabled');
    assert.equal(workspaceState(workspace, 'social'), 'inherit');
});

test('a switch is sent to everyone or to the workspace it names', async () => {
    const { switchUrl } = await import('../../resources/js/modules/platform-admin/domain/feature-switches.ts');

    assert.equal(switchUrl({ feature: 'ideas' }), '/platform/features/ideas');
    assert.equal(switchUrl({ feature: 'ideas', workspaceId: 'w' }), '/platform/workspaces/w/features/ideas');
});
