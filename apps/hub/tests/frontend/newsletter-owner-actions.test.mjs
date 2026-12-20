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

test('newsletter page keeps the subscriber list owner-only', () => {
    const list = [...source.matchAll(/<section\b[\s\S]*?<\/section>/g)]
        .map(([section]) => section)
        .find((section) => section.includes('subscriber.email'));
    assert.ok(list, 'expected the subscriber list');
    assert.match(list, /v-if="isOwner/);

    const pagination = [...source.matchAll(/<nav\b[\s\S]*?<\/nav>/g)]
        .map(([nav]) => nav)
        .find((nav) => nav.includes('subscribers.previous_page_url'));
    assert.ok(pagination, 'expected the subscriber pagination');
    assert.match(pagination, /v-if="isOwner/);
});
