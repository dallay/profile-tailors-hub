import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const source = readFileSync(new URL('../../resources/js/pages/Dashboard.vue', import.meta.url), 'utf8');

test('dashboard uses tenant-owned activity instead of reporting sample revenue or customers', () => {
    assert.match(source, /overview\.memberCount/);
    assert.match(source, /overview\.recentActivity/);
    assert.doesNotMatch(source, /Total Revenue|New Customers|1,250\.00/);
});
