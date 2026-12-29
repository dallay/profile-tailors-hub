import assert from 'node:assert/strict';
import { test } from 'node:test';
import { CalendarDate } from '@internationalized/date';

const calendar = await import('../../resources/js/features/social/domain/calendar.ts').catch(() => ({}));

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

test('a month day shows its first posts and counts the rest', () => {
    assert.equal(typeof calendar.dayPreview, 'function');
    const posts = ['a', 'b', 'c', 'd', 'e'];
    assert.deepEqual(calendar.dayPreview(posts, 3), { shown: ['a', 'b', 'c'], more: 2 });
    assert.deepEqual(calendar.dayPreview(posts.slice(0, 3), 3), { shown: ['a', 'b', 'c'], more: 0 });
    assert.deepEqual(calendar.dayPreview([], 3), { shown: [], more: 0 });
});

test('undated drafts are drafts without a time, in page order', () => {
    assert.equal(typeof calendar.undatedDrafts, 'function');
    const posts = [
        { id: 'old', idea: false, state: 'draft', due_at: null },
        { id: 'idea', idea: true, state: 'draft', due_at: null },
        { id: 'dated', idea: false, state: 'draft', due_at: 100 },
        { id: 'queued', idea: false, state: 'scheduled', due_at: 200 },
        { id: 'failed', idea: false, state: 'failed', due_at: null },
        { id: 'new', idea: false, state: 'draft', due_at: null },
    ];
    assert.deepEqual(
        calendar.undatedDrafts(posts).map((post) => post.id),
        ['old', 'new'],
    );
});

test('a calendar window spans whole local days, also across a daylight saving change', () => {
    const week = calendar.plannerDates(new CalendarDate(2027, 3, 28), 'week');
    const { from, to } = calendar.calendarWindow(week, 'Europe/Madrid');
    // Sunday 28 March 2027 00:00 in Madrid is still winter time (UTC+1); Sunday 4 April is summer time.
    assert.equal(from, Date.parse('2027-03-27T23:00:00Z') / 1000);
    assert.equal(to, Date.parse('2027-04-03T22:00:00Z') / 1000);
    assert.equal(to - from, 7 * 86400 - 3600, 'the week is one hour shorter');
});

test('a month cell counts every post of the day, not only those on the page', () => {
    assert.deepEqual(calendar.dayPreview(['a', 'b', 'c'], 3, 2000), { shown: ['a', 'b', 'c'], more: 1997 });
    assert.deepEqual(calendar.dayPreview(['a'], 3), { shown: ['a'], more: 0 });
});

test('the hour the clock is in stays open while a quarter hour with lead time is left', () => {
    const at = (h, m) => Date.UTC(2026, 11, 29, h, m);
    const hour = (h) => at(h, 0) / 1000;
    // 19:58: 19h is gone, 20h opens at 20:15 (20:03 plus lead time, rounded up to a quarter).
    assert.equal(calendar.firstOpenMinute(hour(19), at(19, 58)), null);
    assert.equal(calendar.firstOpenMinute(hour(20), at(19, 58)), 15);
    assert.equal(calendar.firstOpenMinute(hour(21), at(19, 58)), 0);
    // 19:30: the rest of 19h is still open from 19:45.
    assert.equal(calendar.firstOpenMinute(hour(19), at(19, 30)), 45);
    // 19:50: 19:55 rounds up to 20:00, so 19h has nothing left.
    assert.equal(calendar.firstOpenMinute(hour(19), at(19, 50)), null);
    assert.equal(calendar.firstOpenMinute(null, at(19, 0)), null);
});
