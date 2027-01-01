import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const { deliveryError } = await import('../../resources/js/modules/social/domain/errors.ts');

const messages = (locale) =>
    JSON.parse(
        readFileSync(
            new URL(`../../resources/js/modules/social/presentation/i18n/${locale}.json`, import.meta.url),
            'utf8',
        ),
    );
const english = messages('en');
const spanish = messages('es');
const lookup = (tree, key) => key.split('.').reduce((node, part) => node?.[part], { social: tree });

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
        const key = deliveryError(code);
        assert.ok(key, code);
        const [en, es] = [lookup(english, key), lookup(spanish, key)];
        assert.ok(typeof en === 'string' && !en.includes('_'), code);
        assert.ok(typeof es === 'string' && !es.includes('_'), code);
        assert.notEqual(en, es, code);
    }
});

test('an unknown code has no text, so the page can show it as it is', () => {
    assert.equal(deliveryError('something_new'), undefined);
});
