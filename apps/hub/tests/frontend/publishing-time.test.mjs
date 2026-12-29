import assert from 'node:assert/strict';
import { test } from 'node:test';
import { instant, wallTime } from '../../resources/js/features/social/domain/time.ts';

test('Madrid schedules round-trip in UTC and reject daylight saving gaps and folds', () => {
    const zone = 'Europe/Madrid';
    assert.equal(instant('2026-03-29T02:30', zone), null);
    assert.equal(instant('2026-10-25T02:30', zone), null);
    const epoch = instant('2026-07-14T13:00', zone);
    assert.equal(epoch, Date.parse('2026-07-14T11:00Z') / 1000);
    assert.equal(wallTime(epoch, zone), '2026-07-14T13:00');
});
