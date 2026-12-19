import assert from 'node:assert/strict';
import { test } from 'node:test';
import { hasInputValue } from '../../resources/js/components/ui/questionnaire/useQuestionnaire.ts';

test('questionnaire treats object values as empty answers', () => {
    assert.equal(hasInputValue('  '), false);
    assert.equal(hasInputValue('answer'), true);
    assert.equal(hasInputValue(['', 'answer']), true);
    assert.equal(hasInputValue({ answer: 'yes' }), false);
});
