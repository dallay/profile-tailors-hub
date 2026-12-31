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
    /** Held while a visit is on its way, so the calendar does not load a window of its own. */
    navigating: Ref<boolean>;
};

/** Visits that change the screen or the channel filter, and the reload that keeps posts fresh. */
export function usePublishingNavigation({ workspaceId, network, view, cursor, zone, navigating }: NavigationState) {
    // A calendar view asks for its window in the same visit, so switching never shows it empty.
    function windowFor(target: PublishingView) {
        return target === 'week' || target === 'month'
            ? { ...calendarWindow(plannerDates(cursor.value, target), zone.value), zone: zone.value }
            : {};
    }

    function visit(target: PublishingView, filter: PublishingNetworkFilter) {
        // Set before the visit starts: the calendar's watcher runs before Inertia calls onStart.
        navigating.value = true;
        router.get(
            '/w/' + toValue(workspaceId) + '/publishing',
            { view: target, network: filter, ...windowFor(target) },
            { preserveState: true, preserveScroll: true, onFinish: () => (navigating.value = false) },
        );
    }

    function setView(next: PublishingView) {
        visit(next, toValue(network));
    }

    function setNetwork(next: PublishingNetworkFilter) {
        visit(view.value, next);
    }

    function refresh() {
        refreshPublishingData((options) => router.reload(options));
    }

    return { setView, setNetwork, refresh };
}
