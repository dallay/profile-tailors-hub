import assert from 'node:assert/strict';
import { test } from 'node:test';

const { postText } = await import('../../resources/js/lib/publishing-composer.ts');

const threads = {
    network: 'threads',
    maxCharacters: 500,
    characterCount: 'unicode_scalar_values',
};

test('composer counts characters as the server does, not as UTF-16 units', () => {
    const emoji = '😀'.repeat(500);
    assert.equal(emoji.length, 1000);
    assert.deepEqual(postText(emoji, threads), { count: 500, max: 500, empty: false, over: false });
    assert.deepEqual(postText('😀'.repeat(501), threads), { count: 501, max: 500, empty: false, over: true });
});

test('composer ignores surrounding whitespace the server trims', () => {
    assert.deepEqual(postText(`  ${'a'.repeat(500)}\n\n`, threads), {
        count: 500,
        max: 500,
        empty: false,
        over: false,
    });
    assert.deepEqual(postText(' \n\t ', threads), { count: 0, max: 500, empty: true, over: false });
});

test('publish now asks for confirmation only when it creates a public post', async () => {
    const { confirmsBeforePublishing } = await import('../../resources/js/lib/publishing-composer.ts');
    assert.equal(confirmsBeforePublishing('live'), true);
    for (const target of ['simulated', 'wiremock', null]) {
        assert.equal(confirmsBeforePublishing(target), false);
    }
});
