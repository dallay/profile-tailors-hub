import assert from 'node:assert/strict';
import { test } from 'node:test';
import { serializeKey } from '../../resources/js/components/ui/chart/utils.ts';

test('chart cache keys sort property names by locale-aware alphabetical order', () => {
    const data = { z: 1, ä: 2, a: 3 };
    const expected = JSON.stringify(
        data,
        Object.keys(data).sort((left, right) => left.localeCompare(right)),
    );

    assert.equal(serializeKey(data), expected);
});

test('chart cache keys do not depend on property insertion order', () => {
    const first = { z: 1, ä: 2, a: 3 };
    const second = { a: 3, z: 1, ä: 2 };

    assert.equal(serializeKey(first), serializeKey(second));
});
