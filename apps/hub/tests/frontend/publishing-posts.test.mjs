import assert from 'node:assert/strict';
import { test } from 'node:test';

const { isPublished, livePostUrl, postActions } = await import('../../resources/js/features/social/domain/posts.ts');

test('only a post that went out opens read-only, a test result included', () => {
    assert.equal(isPublished({ state: 'published' }), true);
    assert.equal(isPublished({ state: 'mocked' }), true);
    for (const state of ['draft', 'scheduled', 'queued', 'failed', 'cancelled', 'publishing', 'uncertain']) {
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
    assert.equal(livePostUrl({ state: 'mocked', external_id: 'urn:li:share:1' }), null);
});

const allowed = { idea: false, can_publish: true, can_cancel: true, can_delete: true };
const enabled = (actions) => Object.keys(actions).filter((name) => actions[name]);

test('a scheduled post can go out now, move, be edited, go back to drafts or be cancelled', () => {
    assert.deepEqual(enabled(postActions({ ...allowed, state: 'scheduled' })), [
        'publish',
        'reschedule',
        'edit',
        'moveToDrafts',
        'duplicate',
        'cancel',
    ]);
});

test('only a draft or a cancelled post can be deleted', () => {
    for (const state of ['draft', 'cancelled']) assert.equal(postActions({ ...allowed, state }).delete, true, state);
    for (const state of ['scheduled', 'queued', 'failed', 'publishing', 'published', 'mocked']) {
        assert.equal(postActions({ ...allowed, state }).delete, false, state);
    }
});

test('a post on its way out or already out only duplicates', () => {
    for (const state of ['publishing', 'uncertain', 'published', 'mocked']) {
        assert.deepEqual(enabled(postActions({ ...allowed, state })), ['duplicate'], state);
    }
});

test('a queued post can still be cancelled or edited, but not sent again', () => {
    const actions = postActions({ ...allowed, state: 'queued' });
    assert.equal(actions.publish, false);
    assert.equal(actions.cancel, true);
    assert.equal(actions.edit, true);
});

test('the reader permissions narrow what the state allows', () => {
    const actions = postActions({
        idea: false,
        can_publish: false,
        can_cancel: false,
        can_delete: false,
        state: 'scheduled',
    });
    assert.equal(actions.publish, false);
    assert.equal(actions.reschedule, false);
    assert.equal(actions.cancel, false);
    assert.equal(actions.edit, true);
});

test('every state a post can be in has its actions decided', () => {
    // The states of publications.state, and the test result the WireMock target records.
    const expected = {
        draft: ['publish', 'reschedule', 'edit', 'duplicate', 'delete'],
        scheduled: ['publish', 'reschedule', 'edit', 'moveToDrafts', 'duplicate', 'cancel'],
        queued: ['edit', 'moveToDrafts', 'duplicate', 'cancel'],
        publishing: ['duplicate'],
        published: ['duplicate'],
        mocked: ['duplicate'],
        failed: ['publish', 'reschedule', 'edit', 'moveToDrafts', 'duplicate'],
        uncertain: ['duplicate'],
        cancelled: ['publish', 'reschedule', 'edit', 'moveToDrafts', 'duplicate', 'delete'],
    };
    for (const [state, actions] of Object.entries(expected)) {
        assert.deepEqual(enabled(postActions({ ...allowed, state })), actions, state);
        assert.equal(isPublished({ state }), ['published', 'mocked'].includes(state), state);
    }
});
