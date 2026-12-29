import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { parse } from '@vue/compiler-sfc';

test('workspace settings keeps revoke available for expired pending invitations', () => {
    const settings = readFileSync(new URL('../../resources/js/pages/Workspaces/Settings.vue', import.meta.url), 'utf8');
    assert.deepEqual(parse(settings).errors, []);

    const revokeButton = [...settings.matchAll(/<Button\b[\s\S]*?<\/Button>/g)].find(([button]) =>
        button.includes("action: 'revoke'"),
    );

    assert.ok(revokeButton, 'expected a revoke button');
    assert.match(revokeButton[0], /v-if="invitation\.state === 'pending'"/);
});
