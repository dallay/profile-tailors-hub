import { usePage } from '@inertiajs/vue3';
import { computed, ref, type MaybeRefOrGetter, toValue, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { channelDisplayName, type PublishingNetworkFilter } from '@/features/social/domain/composer';
import { listTabViews, type ListView } from '@/features/social/domain/lists';
import { publishingViewFromUrl, type PublishingView } from '@/lib/application-navigation';

export type CalendarMode = Extract<PublishingView, 'list' | 'week' | 'month'>;

export const calendarModes: CalendarMode[] = ['list', 'week', 'month'];

const pagedViews: readonly PublishingView[] = ['list', 'ideas', 'drafts', 'published', 'attention', 'queue'];

/** Which publishing screen the URL asks for, and the names the page gives it. */
export function usePublishingView(network: MaybeRefOrGetter<PublishingNetworkFilter>) {
    const page = usePage();
    const { t } = useI18n();
    const view = ref(publishingViewFromUrl(page.url));

    watch(
        () => page.url,
        (url) => {
            view.value = publishingViewFromUrl(url);
        },
    );

    const networkName = computed(() => {
        const current = toValue(network);
        return current === 'all' ? t('social.page.allChannels') : channelDisplayName(current);
    });
    const listView = computed<ListView>(
        () =>
            (['ideas', 'drafts', 'queue', 'published', 'attention'] as const).find(
                (candidate) => candidate === view.value,
            ) ?? 'list',
    );
    const isCalendar = computed(() => view.value === 'week' || view.value === 'month');
    const showListTabs = computed(() => listTabViews.some((tab) => tab === view.value));
    const showCalendarModes = computed(() => calendarModes.some((mode) => mode === view.value));
    const isPaged = computed(() => pagedViews.includes(view.value));
    const pageTitle = computed(() => {
        switch (view.value) {
            case 'ideas':
                return t('social.page.title.ideas');
            case 'drafts':
                return t('social.page.title.drafts');
            case 'media':
                return t('social.page.title.media');
            case 'queue':
                return t('social.page.title.queue');
            case 'published':
                return t('social.page.title.published');
            case 'attention':
                return t('social.page.title.attention');
            case 'preferences':
                return t('social.page.title.preferences');
            case 'channels':
                return t('social.page.title.channels');
            case 'insights':
                return t('social.page.title.insights');
            case 'reports':
                return t('social.page.title.reports');
            case 'week':
            case 'month':
                return t('social.page.title.calendar');
            default:
                return toValue(network) === 'all'
                    ? t('social.page.postsAcross')
                    : t('social.page.postsOn', { network: networkName.value });
        }
    });

    return { view, listView, networkName, pageTitle, isCalendar, showListTabs, showCalendarModes, isPaged };
}
