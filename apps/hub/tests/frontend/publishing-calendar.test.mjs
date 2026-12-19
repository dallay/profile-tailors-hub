import assert from 'node:assert/strict';
import { test } from 'node:test';
import { CalendarDate } from '@internationalized/date';

const calendar = await import('../../resources/js/lib/publishing-calendar.ts').catch(() => ({}));

test('weekly and monthly planner ranges start Sunday across month and year boundaries', () => {
    assert.equal(typeof calendar.plannerDates, 'function');
    if (typeof calendar.plannerDates !== 'function') return;

    const cursor = new CalendarDate(2026, 12, 31);
    const week = calendar.plannerDates(cursor, 'week');
    assert.equal(week.length, 7);
    assert.equal(week[0].toString(), '2026-12-27');
    assert.equal(week[6].toString(), '2027-01-02');

    const month = calendar.plannerDates(cursor, 'month');
    assert.equal(month.length, 42);
    assert.equal(month[0].toString(), '2026-11-29');
    assert.equal(month[41].toString(), '2027-01-09');
});

test('planner navigation advances weeks and months without date overflow', () => {
    assert.equal(typeof calendar.movePlannerDate, 'function');
    if (typeof calendar.movePlannerDate !== 'function') return;

    const cursor = new CalendarDate(2026, 12, 31);
    assert.equal(calendar.movePlannerDate(cursor, 'week', 1).toString(), '2027-01-07');
    assert.equal(calendar.movePlannerDate(cursor, 'month', 1).toString(), '2027-01-01');
    assert.equal(calendar.movePlannerDate(cursor, 'month', -1).toString(), '2026-11-01');
});

test('planner slots use the hour from a validated local wall time', () => {
    assert.equal(typeof calendar.hourForLocalTime, 'function');
    if (typeof calendar.hourForLocalTime !== 'function') return;

    assert.equal(calendar.hourForLocalTime('09:34'), 9);
    assert.equal(calendar.hourForLocalTime('23:59'), 23);
    assert.equal(calendar.hourForLocalTime('24:00'), null);
    assert.equal(calendar.hourForLocalTime('9:34'), null);
});

test('hourly timeline exposes every local hour in order', () => {
    assert.deepEqual(
        calendar.TIMELINE_HOURS,
        Array.from({ length: 24 }, (_, hour) => hour),
    );
});
