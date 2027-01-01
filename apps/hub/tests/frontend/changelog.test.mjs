import * as fs from 'node:fs';
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { recentUpdates } from '../../resources/changelog.ts';

await test('the sidebar ships matching localized articles, newest first', () => {
    const english = recentUpdates('en', fs);
    const spanish = recentUpdates('es', fs);
    const keys = (entries) => entries.map(({ date, slug }) => [date, slug]);
    assert.deepEqual(keys(english), keys(spanish));
    assert.ok(english.length > 0 && english.length <= 5);
    for (const entries of [english, spanish]) {
        for (const [index, entry] of entries.entries()) {
            assert.ok(entry.title && entry.summary);
            assert.match(entry.slug, /^[a-z0-9-]+$/);
            assert.ok(Number.isFinite(Date.parse(entry.date)));
            if (index) assert.ok(entries[index - 1].date >= entry.date);
        }
    }
});
