import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { parse } from '@vue/compiler-sfc';

const source = readFileSync(new URL('../../resources/js/pages/Newsletters.vue', import.meta.url), 'utf8');

function buttonContaining(needle) {
    return [...source.matchAll(/<Button\b[\s\S]*?<\/Button\s*>/g)]
        .map(([button]) => button)
        .find((button) => button.includes(needle));
}

test('newsletter page hides owner-only actions from members', () => {
    assert.deepEqual(parse(source).errors, []);

    const send = buttonContaining('send(editing)');
    assert.ok(send, 'expected a send campaign button');
    assert.match(send, /v-if="isOwner/);

    const unsubscribe = buttonContaining('unsubscribe(subscriber.id)');
    assert.ok(unsubscribe, 'expected a record unsubscribe button');
    assert.match(unsubscribe, /v-if="isOwner/);
});

test('newsletter page reads the owner role from the active workspace', () => {
    assert.match(source, /const isOwner = computed\(\(\) => props\.activeWorkspace\.role === 'owner'\);/);
    assert.match(source, /activeWorkspace: \{ id: number; role: string \};/);
});
