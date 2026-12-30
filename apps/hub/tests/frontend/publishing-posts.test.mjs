import assert from 'node:assert/strict';
import { test } from 'node:test';

const { isPublished, livePostUrl } = await import('../../resources/js/features/social/domain/posts.ts');

test('only a post that went out opens read-only', () => {
    assert.equal(isPublished({ state: 'published' }), true);
    for (const state of ['draft', 'scheduled', 'queued', 'failed', 'cancelled', 'mocked']) {
        assert.equal(isPublished({ state }), false, state);
    }
});

test('a published LinkedIn post links to its feed address', () => {
    assert.equal(
        livePostUrl({ state: 'published', external_id: 'urn:li:share:7280000000000000000' }),
        'https://www.linkedin.com/feed/update/urn:li:share:7280000000000000000/',
    );
});

test('a post without a public address has no live link', () => {
    assert.equal(livePostUrl({ state: 'published', external_id: '17900000000000000' }), null);
    assert.equal(livePostUrl({ state: 'published', external_id: null }), null);
    assert.equal(livePostUrl({ state: 'failed', external_id: 'urn:li:share:1' }), null);
});
