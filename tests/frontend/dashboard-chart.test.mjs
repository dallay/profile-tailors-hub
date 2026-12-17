import assert from 'node:assert/strict';
import { test } from 'node:test';
import { filterVisitorsByRange } from '../../resources/js/lib/dashboard-chart.ts';

const referenceDate = new Date('2024-06-30T00:00:00.000Z');
const points = [
    '2024-04-01',
    '2024-04-02',
    '2024-05-30',
    '2024-05-31',
    '2024-06-22',
    '2024-06-23',
    '2024-06-30',
    '2024-07-01',
].map((date) => ({ date: new Date(`${date}T00:00:00.000Z`) }));

test('the 90-day chart range includes data from April 1', () => {
    const filtered = filterVisitorsByRange(points, '90d', referenceDate);

    assert.deepEqual(
        filtered.map(({ date }) => date.toISOString().slice(0, 10)),
        ['2024-04-01', '2024-04-02', '2024-05-30', '2024-05-31', '2024-06-22', '2024-06-23', '2024-06-30'],
    );
});

test('the 30-day chart range starts at May 31', () => {
    const filtered = filterVisitorsByRange(points, '30d', referenceDate);

    assert.deepEqual(
        filtered.map(({ date }) => date.toISOString().slice(0, 10)),
        ['2024-05-31', '2024-06-22', '2024-06-23', '2024-06-30'],
    );
});

test('the 7-day chart range starts at June 23', () => {
    const filtered = filterVisitorsByRange(points, '7d', referenceDate);

    assert.deepEqual(
        filtered.map(({ date }) => date.toISOString().slice(0, 10)),
        ['2024-06-23', '2024-06-30'],
    );
});
