import assert from 'node:assert/strict';
import { readdirSync } from 'node:fs';
import { join } from 'node:path';
import { test } from 'node:test';

const { foldText, previewAuthor, previewNetwork } = await import('../../resources/js/modules/social/domain/preview.ts');

test('a feed folds long posts after a number of characters or lines, whichever comes first', () => {
    const limits = { characters: 10, lines: 2 };
    assert.deepEqual(foldText('short', limits), { text: 'short', folded: false });
    assert.deepEqual(foldText('abcdefghijklmnop', limits), { text: 'abcdefghij', folded: true });
    assert.deepEqual(foldText('one\ntwo\nthree', limits), { text: 'one\ntwo', folded: true });
    // Emoji count as one character each, as the server counts them.
    assert.deepEqual(foldText('😀'.repeat(12), limits), { text: '😀'.repeat(10), folded: true });
});

test('the author handle comes from the profile name', () => {
    assert.equal(previewAuthor('Yuniel Acosta Pérez').handle, 'yunielacostaperez');
    assert.equal(previewAuthor('yacosta738').handle, 'yacosta738');
    assert.equal(previewAuthor('—').handle, 'profile');
});

test('every network preview file is found by its network key', () => {
    const dir = join(import.meta.dirname, '../../resources/js/modules/social/presentation/components/previews');
    const networks = readdirSync(dir)
        .filter((file) => file.endsWith('Preview.vue'))
        .map((file) => previewNetwork(`./previews/${file}`));
    assert.ok(networks.includes('linkedin'));
    assert.ok(networks.includes('threads'));
    assert.equal(
        previewNetwork('/resources/js/modules/social/presentation/components/previews/FacebookPreview.vue'),
        'facebook',
    );
});
