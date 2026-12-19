import type { CalendarDate } from '@internationalized/date';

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

export function hourForLocalTime(value: string) {
    const match = /^([01]\d|2[0-3]):([0-5]\d)$/.exec(value);
    return match ? Number(match[1]) : null;
}
