import assert from 'node:assert/strict';
import { test } from 'node:test';

const { postList, postListTabs } = await import('../../resources/js/features/social/domain/lists.ts');

const posts = [
    { id: 'idea', idea: true, state: 'draft' },
    { id: 'draft', idea: false, state: 'draft' },
    { id: 'scheduled', idea: false, state: 'scheduled' },
    { id: 'queued', idea: false, state: 'queued' },
    { id: 'sending', idea: false, state: 'publishing' },
    { id: 'sent', idea: false, state: 'published' },
    { id: 'failed', idea: false, state: 'failed' },
    { id: 'uncertain', idea: false, state: 'uncertain' },
];
const ids = (list) => list.map((post) => post.id);

test('each list holds the posts its view shows', () => {
    assert.deepEqual(ids(postList(posts, 'ideas')), ['idea']);
    assert.deepEqual(ids(postList(posts, 'drafts')), ['draft']);
    assert.deepEqual(ids(postList(posts, 'queue')), ['scheduled', 'queued', 'sending']);
    assert.deepEqual(ids(postList(posts, 'published')), ['sent']);
    assert.deepEqual(ids(postList(posts, 'attention')), ['failed', 'uncertain']);
    assert.deepEqual(ids(postList(posts, 'list')), [
        'draft',
        'scheduled',
        'queued',
        'sending',
        'sent',
        'failed',
        'uncertain',
    ]);
});

test('tabs show the counts the server keeps for the whole channel', () => {
    const counts = {
        ideas: 4,
        drafts: 106,
        queue: 3,
        published: 9,
        attention: 2,
        all: 120,
        scheduled: 1,
        queued: 2,
        failed: 1,
        uncertain: 1,
        measured: 120,
    };
    assert.deepEqual(postListTabs(counts), [
        { view: 'queue', count: 3 },
        { view: 'drafts', count: 106 },
        { view: 'published', count: 9 },
        { view: 'attention', count: 2 },
        { view: 'list', count: 120 },
    ]);
});
