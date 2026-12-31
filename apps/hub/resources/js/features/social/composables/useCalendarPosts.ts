import type { CalendarDate } from '@internationalized/date';
import { computed, type ComputedRef, type MaybeRefOrGetter, type Ref, toValue } from 'vue';
import { dayPreview, undatedDrafts } from '@/features/social/domain/calendar';
import type { PublishingPost } from '@/features/social/domain/posts';
import { wallTime } from '@/features/social/domain/time';

export type CalendarSummary = { days: { day: string; total: number }[]; undated: number } | null;

export type PartialDay = { date: CalendarDate; total: number; shown: number };

// A month cell lists this many posts; the rest open in the week view.
const monthDayLimit = 3;

/** The loaded posts placed on the calendar's days, against the server's exact count per day. */
export function useCalendarPosts(
    posts: MaybeRefOrGetter<PublishingPost[]>,
    summary: MaybeRefOrGetter<CalendarSummary>,
    dates: ComputedRef<CalendarDate[]>,
    zone: Ref<string>,
) {
    const byDay = computed(() => {
        const days = new Map<string, PublishingPost[]>();
        for (const entry of toValue(posts)) {
            if (!entry.due_at || entry.state === 'cancelled' || entry.idea) continue;
            const day = wallTime(entry.due_at, zone.value).slice(0, 10);
            if (!days.has(day)) days.set(day, []);
            days.get(day)?.push(entry);
        }
        for (const dayEntries of days.values())
            dayEntries.sort((left, right) => (left.due_at ?? 0) - (right.due_at ?? 0));
        return days;
    });
    const dayTotals = computed(() => new Map((toValue(summary)?.days ?? []).map((day) => [day.day, day.total])));
    const hasVisibleEntries = computed(() => dates.value.some((date) => dayTotals.value.has(date.toString())));
    // Days whose posts the week view could not all list; the page names them and how many it left out.
    const partialDays = computed<PartialDay[]>(() =>
        dates.value.flatMap((date) => {
            const total = dayTotals.value.get(date.toString()) ?? 0;
            const shown = byDay.value.get(date.toString())?.length ?? 0;
            return total > shown ? [{ date, total, shown }] : [];
        }),
    );
    const undated = computed(() => undatedDrafts(toValue(posts)));
    const undatedTotal = computed(() => toValue(summary)?.undated ?? undated.value.length);

    function previewOf(day: CalendarDate) {
        const key = day.toString();
        return dayPreview(byDay.value.get(key) ?? [], monthDayLimit, dayTotals.value.get(key));
    }

    return { hasVisibleEntries, partialDays, undated, undatedTotal, previewOf };
}
