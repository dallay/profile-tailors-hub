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
    assert.match(source, /t\('marketing request', 'solicitud de marketing'\)/);
});
