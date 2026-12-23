import assert from 'node:assert/strict';
import { test } from 'node:test';

const { postList, postListTabs } = await import('../../resources/js/lib/publishing-lists.ts');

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

test('tabs count the same posts their lists show', () => {
    assert.deepEqual(postListTabs(posts), [
        { view: 'queue', count: 3 },
        { view: 'drafts', count: 1 },
        { view: 'published', count: 1 },
        { view: 'attention', count: 2 },
        { view: 'list', count: 7 },
    ]);
});
