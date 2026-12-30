import assert from 'node:assert/strict';
import { test } from 'node:test';
import { instant, openSlotMinute, wallTime } from '../../resources/js/features/social/domain/time.ts';

test('Madrid schedules round-trip in UTC and reject daylight saving gaps and folds', () => {
    const zone = 'Europe/Madrid';
    assert.equal(instant('2026-03-29T02:30', zone), null);
    assert.equal(instant('2026-10-25T02:30', zone), null);
    const epoch = instant('2026-07-14T13:00', zone);
    assert.equal(epoch, Date.parse('2026-07-14T11:00Z') / 1000);
    assert.equal(wallTime(epoch, zone), '2026-07-14T13:00');
});

test('the hour the clock is in stays open while a quarter hour with lead time is left', () => {
    const now = (h, m) => Date.UTC(2026, 11, 29, h, m);
    const open = (h, at) => openSlotMinute('2026-12-29', h, 'UTC', at);
    // 19:58: 19h is gone, 20h opens at 20:15 (20:03 plus lead time, rounded up to a quarter).
    assert.equal(open(19, now(19, 58)), null);
    assert.equal(open(20, now(19, 58)), 15);
    assert.equal(open(21, now(19, 58)), 0);
    // 19:30: the rest of 19h is still open from 19:45.
    assert.equal(open(19, now(19, 30)), 45);
    // 19:50: 19:55 rounds up to 20:00, so 19h has nothing left.
    assert.equal(open(19, now(19, 50)), null);
});

test('a calendar slot never offers a wall time a clock change skips or repeats', () => {
    const before = Date.UTC(2026, 0, 1);
    // Madrid skips 02:00-02:59 on 2027-03-28, so that hour has no time to offer.
    assert.equal(openSlotMinute('2027-03-28', 2, 'Europe/Madrid', before), null);
    assert.equal(openSlotMinute('2027-03-28', 3, 'Europe/Madrid', before), 0);
    // Lord Howe turns back half an hour at 02:00 on 2027-04-04: 01:30-01:59 happen twice.
    assert.equal(openSlotMinute('2027-04-04', 1, 'Australia/Lord_Howe', before), 0);
    assert.equal(openSlotMinute('2027-04-04', 1, 'Australia/Lord_Howe', Date.UTC(2027, 3, 3, 14, 10)), 15);
    assert.equal(
        openSlotMinute('2027-04-04', 1, 'Australia/Lord_Howe', Date.UTC(2027, 3, 3, 14, 20)),
        null,
        'at 01:20 the quarters left, 01:30 and 01:45, both happen twice',
    );
});
