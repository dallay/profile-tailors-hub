import assert from 'node:assert/strict';
import { test } from 'node:test';

const { deliveryError } = await import('../../resources/js/features/social/domain/errors.ts');

// Every code the worker and delivery guard store on a publication.
const stored = [
    'access_check',
    'access_revoked',
    'author_left',
    'check_provider',
    'container',
    'disabled',
    'https_required',
    'image',
    'rate_limit',
    'reconnect',
    'rejected',
    'target_changed',
];

test('every stored delivery error reads as words in English and Spanish', () => {
    for (const code of stored) {
        const [english, spanish] = deliveryError(code) ?? [];
        assert.ok(english && !english.includes('_'), code);
        assert.ok(spanish && !spanish.includes('_'), code);
        assert.notEqual(english, spanish, code);
    }
});

test('an unknown code has no text, so the page can show it as it is', () => {
    assert.equal(deliveryError('something_new'), undefined);
});
