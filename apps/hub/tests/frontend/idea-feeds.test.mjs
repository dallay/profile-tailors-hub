import assert from 'node:assert/strict';
import { test } from 'node:test';

const { hostOf, timeAgo } = await import('../../resources/js/features/ideas/domain/feeds.ts');

test('article times read as how long ago they were, in the reader language', () => {
    const now = 1_900_000_000;
    assert.equal(timeAgo(now - 30, now, 'en'), 'now');
    assert.equal(timeAgo(now - 5 * 60, now, 'en'), '5 minutes ago');
    assert.equal(timeAgo(now - 26 * 3600, now, 'en'), 'yesterday');
    assert.equal(timeAgo(now - 3 * 3600, now, 'es'), 'hace 3 horas');
    assert.equal(timeAgo(now + 600, now, 'en'), 'now', 'a date ahead of the clock counts as now');
});

test('a source label is the link host without www', () => {
    assert.equal(hostOf('https://www.theverge.com/2024/1/1/story'), 'theverge.com');
    assert.equal(hostOf('not a url'), null);
    assert.equal(hostOf(null), null);
});
