import assert from 'node:assert/strict';
import { test } from 'node:test';
import { normalizeLinkSlug } from '../../resources/js/lib/link-slug.ts';

test('short-link slugs normalize accents and collapse separator runs', () => {
    assert.equal(normalizeLinkSlug('  Café / hello---world!  '), 'cafe-hello-world');
    assert.equal(normalizeLinkSlug('Déjà vu'), 'deja-vu');
    assert.equal(normalizeLinkSlug(' --.--- '), '');
    assert.equal(normalizeLinkSlug('hello' + '-'.repeat(10000) + 'world'), 'hello-world');
    assert.equal(normalizeLinkSlug('-'.repeat(10000) + 'a' + '-'.repeat(10000)), 'a');
});
