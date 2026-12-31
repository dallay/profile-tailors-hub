import type { CalendarDate } from '@internationalized/date';
import { router } from '@inertiajs/vue3';
import { type MaybeRefOrGetter, type Ref, toValue } from 'vue';
import { calendarWindow, plannerDates } from '@/features/social/domain/calendar';
import type { PublishingNetworkFilter } from '@/features/social/domain/composer';
import { refreshPublishingData } from '@/features/social/domain/delivery-target';
import type { PublishingView } from '@/lib/application-navigation';

type NavigationState = {
    workspaceId: MaybeRefOrGetter<string>;
    network: MaybeRefOrGetter<PublishingNetworkFilter>;
    view: Ref<PublishingView>;
    cursor: Ref<CalendarDate>;
    zone: Ref<string>;
};

/** Visits that change the screen or the channel filter, and the reload that keeps posts fresh. */
export function usePublishingNavigation({ workspaceId, network, view, cursor, zone }: NavigationState) {
    // A calendar view asks for its window in the same visit, so switching never shows it empty.
    function windowFor(target: PublishingView, at: CalendarDate) {
        return target === 'week' || target === 'month'
            ? { ...calendarWindow(plannerDates(at, target), zone.value), zone: zone.value }
            : {};
    }

    function visit(target: PublishingView, filter: PublishingNetworkFilter, at?: CalendarDate) {
        router.get(
            '/w/' + toValue(workspaceId) + '/publishing',
            { view: target, network: filter, ...windowFor(target, at ?? cursor.value) },
            {
                preserveState: true,
                preserveScroll: true,
                // Moving the cursor before the view changes would load the old view at the new day,
                // and that request would replace this visit.
                onSuccess: () => {
                    if (at) cursor.value = at;
                },
            },
        );
    }

    /** Shows `next`, at the day `at` when given. */
    function setView(next: PublishingView, at?: CalendarDate) {
        visit(next, toValue(network), at);
    }

    function setNetwork(next: PublishingNetworkFilter) {
        visit(view.value, next);
    }

    function refresh() {
        refreshPublishingData((options) => router.reload(options));
    }

    return { setView, setNetwork, refresh };
}
