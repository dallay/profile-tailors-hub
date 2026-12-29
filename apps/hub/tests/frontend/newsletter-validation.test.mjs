import assert from 'node:assert/strict';
import { test } from 'node:test';

const validation = await import('../../resources/js/lib/newsletter-validation.ts').catch(() => undefined);

test('campaign body validation enforces the trimmed UTF-8 byte limit', () => {
    assert.equal(typeof validation?.isCampaignBodyWithinByteLimit, 'function');

    const isWithinLimit = validation.isCampaignBodyWithinByteLimit;
    assert.equal(isWithinLimit(` ${'a'.repeat(100_000)} `), true);
    assert.equal(isWithinLimit('a'.repeat(100_001)), false);
    assert.equal(isWithinLimit('😀'.repeat(25_001)), false);
});
