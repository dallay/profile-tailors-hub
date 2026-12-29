import { CalendarDate } from '@internationalized/date';

export type PlannerView = 'week' | 'month';

export const TIMELINE_HOURS = Array.from({ length: 24 }, (_, hour) => hour);

export function plannerDates(date: CalendarDate, view: PlannerView) {
    const anchor = view === 'month' ? date.set({ day: 1 }) : date;
    const daysSinceSunday = new Date(Date.UTC(anchor.year, anchor.month - 1, anchor.day)).getUTCDay();
    const start = anchor.subtract({ days: daysSinceSunday });
    const count = view === 'month' ? 42 : 7;

    return Array.from({ length: count }, (_, index) => start.add({ days: index }));
}

export function movePlannerDate(date: CalendarDate, view: PlannerView, direction: number) {
    const anchor = view === 'month' ? date.set({ day: 1 }) : date;
    return view === 'month' ? anchor.add({ months: direction }) : anchor.add({ days: 7 * direction });
}

/** The calendar day of a `YYYY-MM-DD` wall-clock date. */
export function calendarDate(value: string) {
    const [year, month, day] = value.split('-').map(Number);
    return new CalendarDate(year, month, day);
}

/** A calendar day has no time zone, so it is formatted at UTC midnight to keep its date. */
export function formatCalendarDate(date: CalendarDate, locale: string, options: Intl.DateTimeFormatOptions) {
    return new Intl.DateTimeFormat(locale, { ...options, timeZone: 'UTC' }).format(date.toDate('UTC'));
}

export function hourForLocalTime(value: string) {
    const match = /^([01]\d|2[0-3]):([0-5]\d)$/.exec(value);
    return match ? Number(match[1]) : null;
}

/** Month cells show their first posts; the rest are counted and reached through the week view.
 * `total` is the day's exact count from the server when the page holds only some of its posts. */
export function dayPreview<T>(posts: readonly T[], limit: number, total = posts.length): { shown: T[]; more: number } {
    const shown = posts.slice(0, limit);
    return { shown, more: Math.max(0, total - shown.length) };
}

/** The instants a calendar shows: from the first day's local midnight to the midnight after the
 * last day, in `zone`, so a day that gains or loses an hour keeps all of it. */
export function calendarWindow(dates: readonly CalendarDate[], zone: string): { from: number; to: number } {
    const first = dates[0];
    const last = dates[dates.length - 1];
    return {
        from: Math.floor(first.toDate(zone).getTime() / 1000),
        to: Math.floor(last.add({ days: 1 }).toDate(zone).getTime() / 1000),
    };
}

/** Drafts with no time yet, which the calendar grid cannot place. Ideas stay on the Ideas board. */
export function undatedDrafts<T extends { idea: boolean; state: string; due_at: number | null }>(
    posts: readonly T[],
): T[] {
    return posts.filter((post) => !post.idea && post.state === 'draft' && post.due_at === null);
}

// A post needs a few minutes of lead time, and the composer offers quarter hours.
const LEAD_MINUTES = 5;
const STEP_MINUTES = 15;

/**
 * The first minute of an hour starting at `start` (Unix seconds) that a post can still take at
 * `now` (milliseconds), or null once the hour has no time left.
 */
export function firstOpenMinute(start: number | null, now: number): number | null {
    if (start === null) return null;
    const earliest = now + LEAD_MINUTES * 60_000;
    if (start * 1000 >= earliest) return 0;
    const minute = Math.ceil((earliest - start * 1000) / 60_000 / STEP_MINUTES) * STEP_MINUTES;
    return minute < 60 ? minute : null;
}
