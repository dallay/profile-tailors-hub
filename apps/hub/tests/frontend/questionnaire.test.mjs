import assert from 'node:assert/strict';
import { test } from 'node:test';
import { getShortcutKeys, hasInputValue } from '../../resources/js/components/ui/questionnaire/useQuestionnaire.ts';

test('questionnaire treats object values as empty answers', () => {
    assert.equal(hasInputValue('  '), false);
    assert.equal(hasInputValue('answer'), true);
    assert.equal(hasInputValue(['', 'answer']), true);
    assert.equal(hasInputValue({ answer: 'yes' }), false);
});

test('questionnaire shortcuts retain the exact A–Z and 1–9 sequences', () => {
    assert.deepEqual(getShortcutKeys('letters'), 'ABCDEFGHIJKLMNOPQRSTUVWXYZ'.split(''));
    assert.deepEqual(getShortcutKeys('numbers'), '123456789'.split(''));
    assert.deepEqual(getShortcutKeys(null), []);
});
