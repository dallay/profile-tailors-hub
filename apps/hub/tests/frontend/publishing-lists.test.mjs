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

test('the page trail survives a reload and steps back one page at a time', async () => {
    const { pageTrail, pageUrl } = await import('../../resources/js/lib/publishing-lists.ts');
    const first = '/w/1/publishing?view=drafts&network=linkedin';
    assert.deepEqual(pageTrail(first), []);
    const second = pageUrl(first, ['a']);
    assert.equal(second, '/w/1/publishing?view=drafts&network=linkedin&after=a');
    const third = pageUrl(second, ['a', 'b']);
    // Reloading or opening the third page's link knows both earlier pages.
    assert.deepEqual(pageTrail(third), ['a', 'b']);
    assert.deepEqual(pageTrail(pageUrl(third, pageTrail(third).slice(0, -1))), ['a']);
    assert.equal(pageUrl(third, []), first);
    // A trail without a current cursor is ignored, so another list starts at its first page.
    assert.deepEqual(pageTrail('/w/1/publishing?view=list&trail=a,b'), []);
});
