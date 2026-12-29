import assert from 'node:assert/strict';
import { test } from 'node:test';

const { blockerText, itemCount, keptSummary, movedSummary, statusText } =
    await import('../../resources/js/features/social/domain/transfers.ts');

test('every blocker the server reports reads as words in English and Spanish', () => {
    for (const code of ['posts_need_images', 'images_used_elsewhere', 'nothing_to_share', 'author_left']) {
        for (const count of [0, 1, 3]) {
            const [english, spanish] = blockerText({ code, count }) ?? [];
            assert.ok(english && !english.includes('_') && !english.includes('undefined'), `${code} ${count}`);
            assert.ok(spanish && spanish !== english && !spanish.includes('undefined'), `${code} ${count}`);
        }
    }
    assert.equal(blockerText({ code: 'unknown', count: 1 }), undefined);
});

test('the summary counts each kind that moves and agrees in number', () => {
    assert.deepEqual(movedSummary({ posts: 2, ideas: 1, media: 0 }), ['2 posts · 1 idea', '2 publicaciones · 1 idea']);
    assert.deepEqual(movedSummary({ posts: 0, ideas: 0, media: 1 }), ['1 image', '1 imagen']);
    assert.deepEqual(movedSummary({ posts: 0, ideas: 0, media: 0 }), ['Nothing', 'Nada']);
});

test('every request status has a label', () => {
    for (const status of ['pending', 'rejected', 'cancelled', 'applied', 'undone']) {
        const [english, spanish] = statusText(status);
        assert.ok(english && spanish, status);
    }
});

test('undo names what stays shared and what is gone, and nothing when all goes back', () => {
    const none = { restore_posts: 2, restore_media: 1, kept_posts: 0, kept_media: 0, missing: 0, blockers: [] };
    assert.equal(keptSummary(none), undefined);
    assert.deepEqual(keptSummary({ ...none, kept_posts: 1, missing: 2 }), [
        '1 item was changed since and stays shared. 2 items no longer exist.',
        '1 elemento cambió desde entonces y sigue compartido. 2 elementos ya no existen.',
    ]);
});

test('a count that mixes posts, ideas and images names items', () => {
    assert.deepEqual(itemCount(1), ['1 item', '1 elemento']);
    assert.deepEqual(itemCount(3), ['3 items', '3 elementos']);
});
