import type { CalendarDate } from '@internationalized/date';
import { router, usePage } from '@inertiajs/vue3';
import { computed, ref, shallowRef, watch, type Ref } from 'vue';
import { useI18n } from 'vue-i18n';
import {
    calendarDate,
    calendarWindow,
    formatCalendarDate,
    movePlannerDate,
    plannerDates,
} from '@/features/social/domain/calendar';
import { wallTime } from '@/features/social/domain/time';
import type { PublishingView } from '@/lib/application-navigation';

/** The days the calendar shows, the reader's today, and the server window that loads them. */
export function useCalendarPeriod(view: Ref<PublishingView>, zone: Ref<string>) {
    const page = usePage();
    const { locale } = useI18n();
    const calendarNow = ref(Date.now());
    const today = computed(() => wallTime(calendarNow.value / 1000, zone.value).slice(0, 10));
    const todayDate = computed(() => calendarDate(today.value));
    const cursor = shallowRef(calendarDate(today.value));
    const dates = computed(() => plannerDates(cursor.value, view.value === 'month' ? 'month' : 'week'));
    /**
     * Set while a visit to another view is on its way. That visit carries its own window, so the
     * calendar must not chase the cursor it moved: from the month, opening a day of the next month
     * would otherwise load that month and cancel the visit to the week.
     */
    const navigating = shallowRef(false);

    function format(date: CalendarDate, options: Intl.DateTimeFormatOptions) {
        return formatCalendarDate(date, locale.value, options);
    }

    const periodLabel = computed(() => {
        if (view.value === 'month') return format(cursor.value, { month: 'long', year: 'numeric' });
        const first = dates.value[0];
        const last = dates.value[6];
        if (first.year === last.year && first.month === last.month) {
            return `${format(first, { month: 'short' })} ${first.day} – ${last.day}, ${last.year}`;
        }
        return `${format(first, { month: 'short', day: 'numeric' })} – ${format(last, {
            month: 'short',
            day: 'numeric',
            year: 'numeric',
        })}`;
    });

    // The calendar asks the server for exactly the visible days, in the reader's own time zone. It
    // also watches the URL, so a link or a back step that drops the window loads it again, and a
    // newer request cancels an older one that has not answered yet.
    const loading = ref(false);
    let calendarRequest: { cancel: () => void } | undefined;
    watch(
        () =>
            !navigating.value && (view.value === 'week' || view.value === 'month')
                ? { ...calendarWindow(dates.value, zone.value), zone: zone.value, url: page.url }
                : null,
        (window) => {
            if (!window || typeof document === 'undefined') return;
            const url = new URL(window.url, 'http://localhost');
            const wanted = { from: String(window.from), to: String(window.to), zone: window.zone };
            if (Object.entries(wanted).every(([key, value]) => url.searchParams.get(key) === value)) return;
            for (const [key, value] of Object.entries(wanted)) url.searchParams.set(key, value);
            url.searchParams.delete('after');
            url.searchParams.delete('before');
            calendarRequest?.cancel();
            let mine: { cancel: () => void } | undefined;
            router.get(
                url.pathname + url.search,
                {},
                {
                    preserveState: true,
                    preserveScroll: true,
                    replace: true,
                    only: ['posts', 'calendar', 'postCounts', 'heldSlots', 'nextCursor', 'prevCursor'],
                    onCancelToken: (token) => (calendarRequest = mine = token),
                    onStart: () => (loading.value = true),
                    onFinish: () => {
                        // A cancelled request finishes after its replacement started; leave that one be.
                        if (calendarRequest !== mine) return;
                        loading.value = false;
                        calendarRequest = undefined;
                    },
                },
            );
        },
        { immediate: true },
    );

    /** Moves the reader's clock on, so a day that has just gone by stops taking posts. */
    function tick() {
        calendarNow.value = Date.now();
    }

    function move(n: number) {
        cursor.value = movePlannerDate(cursor.value, view.value === 'month' ? 'month' : 'week', n);
    }

    function goToday() {
        tick();
        cursor.value = todayDate.value;
    }

    /** A day that has gone by takes no new post, as the week view's past hours do. */
    function isPastDay(day: CalendarDate) {
        return day.toString() < today.value;
    }

    function isToday(date: CalendarDate) {
        return date.compare(todayDate.value) === 0;
    }

    function isInCurrentMonth(date: CalendarDate) {
        return view.value !== 'month' || (date.year === cursor.value.year && date.month === cursor.value.month);
    }

    return {
        cursor,
        dates,
        navigating,
        periodLabel,
        loading,
        tick,
        move,
        goToday,
        isPastDay,
        isToday,
        isInCurrentMonth,
    };
}
