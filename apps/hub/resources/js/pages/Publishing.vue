<script setup lang="ts">
import MediaLibrary from '@/components/publishing/MediaLibrary.vue';
import AccountSharing from '@/components/publishing/AccountSharing.vue';
import PublishingPreferences from '@/components/publishing/PublishingPreferences.vue';
import PublishingPostPreview from '@/components/publishing/PublishingPostPreview.vue';
import PublishingQueue from '@/components/publishing/PublishingQueue.vue';
import PublishingWeekCalendar from '@/components/publishing/PublishingWeekCalendar.vue';
import WorkspaceSharing from '@/components/publishing/WorkspaceSharing.vue';
import type { TransferOverview } from '@/lib/publishing-transfers';
import type { ChannelAccount, ShareRequest } from '@/lib/publishing-account-shares';
import { CalendarDate } from '@internationalized/date';
import { Link, router, usePage } from '@inertiajs/vue3';
import { ChevronLeft, ChevronRight, Plus, X } from '@lucide/vue';
import { computed, ref, shallowRef, onUnmounted, onMounted, watch } from 'vue';
import { Button, buttonVariants } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { Textarea } from '@/components/ui/textarea';
import { Pagination, PaginationContent, PaginationNext, PaginationPrevious } from '@/components/ui/pagination';
import { Badge } from '@/components/ui/badge';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Dialog, DialogContent, DialogHeader, DialogTitle, DialogDescription } from '@/components/ui/dialog';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Table, TableBody, TableCaption, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { post, RequestError } from '@/lib/workspace-requests';
import { calendarWindow, dayPreview, movePlannerDate, plannerDates, undatedDrafts } from '@/lib/publishing-calendar';
import { instant, wallTime } from '@/lib/publishing-time';
import { refreshPublishingData, submitPublishingRequest } from '@/lib/publishing-delivery-target';
import { deliveryError } from '@/lib/publishing-errors';
import { nextFreeSlot as queueSlotAfter, type Hold } from '@/lib/publishing-queue';
import { listTabViews, postList, postListTabs, type ListView, type PostCounts } from '@/lib/publishing-lists';
import {
    ALL_CHANNELS,
    anyChannelConfirmsPublish,
    channelDisplayName,
    disconnectedChannels,
    evaluateChannels,
    formatBatchErrors,
    postText,
    unqueueableChannels,
    type ChannelMap,
    type DeliveryTarget,
    type PublishingCapability,
    type PublishingChannelKey,
    type PublishingNetworkFilter,
} from '@/lib/publishing-composer';
import { publishingViewFromUrl, type PublishingView } from '@/lib/application-navigation';
import { t } from '@/lib/locale';
import { cn } from '@/lib/utils';
import WorkspaceShell from './Workspaces/WorkspaceShell.vue';

type Entry = {
    idea: boolean;
    media_id: string | null;
    id: string;
    network: PublishingChannelKey;
    revision: number;
    body: string;
    state: string;
    due_at: number | null;
    zone: string | null;
    error: string | null;
    external_id: string | null;
    driver: string;
    visibility: 'private' | 'workspace';
    author: string;
    mine: boolean;
    can_delete: boolean;
    can_publish: boolean;
    can_cancel: boolean;
};
type CalendarMode = Extract<PublishingView, 'list' | 'week' | 'month'>;
const props = defineProps<{
    activeWorkspace: { id: string; name: string; role: string };
    /** One window of posts: a page of the current list, or the calendar's visible days. */
    posts: Entry[];
    nextCursor: string | null;
    prevCursor: string | null;
    postCounts: PostCounts;
    calendar: { days: { day: string; total: number }[]; undated: number } | null;
    heldSlots: Hold[];
    transfers: TransferOverview;
    accounts: ChannelAccount[];
    accountShares: ShareRequest[];
    network: PublishingNetworkFilter;
    channels: ChannelMap;
    csrfToken: string;
    connected: boolean;
    driver: string;
    deliveryTarget: DeliveryTarget;
    schedule: { enabled: boolean; timeZone: string; slots: { weekday: number; localTime: string }[] };
    upcomingSlots: number[];
    capabilities: PublishingCapability;
}>();
const page = usePage();
const base = computed(() => '/w/' + props.activeWorkspace.id + '/publishing/');
const mediaBase = computed(() => '/w/' + props.activeWorkspace.id + '/media');
const mediaId = ref<string>();
const mediaRefresh = ref(0);
// An in-flight media mutation can complete after the composer unmounts. Only invalidate
// the current workspace, while keeping picker selection local to the originating component.
function invalidateMedia(path: string) {
    if (path === mediaBase.value) mediaRefresh.value++;
}
const networkName = computed(() =>
    props.network === 'all' ? t('All channels', 'Todos los canales') : channelDisplayName(props.network),
);
const networkFilterOptions: { value: PublishingNetworkFilter; label: () => string }[] = [
    { value: 'all', label: () => t('All channels', 'Todos los canales') },
    { value: 'linkedin', label: () => 'LinkedIn' },
    { value: 'threads', label: () => 'Threads' },
];
const calendarModes: CalendarMode[] = ['list', 'week', 'month'];
const busy = ref(false),
    open = ref(false),
    error = ref(''),
    body = ref(''),
    local = ref('');
const selected = ref<Entry>();
const selectedChannels = ref<PublishingChannelKey[]>(['linkedin']);
const channelOverrides = ref<Partial<Record<PublishingChannelKey, string | undefined>>>({});
const activeCopyTab = ref<'shared' | PublishingChannelKey>('shared');

const composerChannels = computed<PublishingChannelKey[]>(() =>
    selected.value ? [selected.value.network] : selectedChannels.value,
);
const channelCapabilities = computed(() => ({
    linkedin: props.channels.linkedin.capabilities,
    threads: props.channels.threads.capabilities,
}));
const channelEvaluations = computed(() =>
    evaluateChannels(composerChannels.value, body.value, channelOverrides.value, channelCapabilities.value),
);
const overLimitEvaluations = computed(() => channelEvaluations.value.filter((item) => item.status.over));
const activeChannelKey = computed<PublishingChannelKey>(() => {
    if (selected.value) return selected.value.network;
    if (activeCopyTab.value !== 'shared') return activeCopyTab.value;
    return composerChannels.value[0] ?? 'linkedin';
});
const activeTabCustomized = computed(
    () => activeCopyTab.value !== 'shared' && channelOverrides.value[activeCopyTab.value] !== undefined,
);
const activeCopyText = computed({
    get: () => {
        if (selected.value || activeCopyTab.value === 'shared') return body.value;
        return channelOverrides.value[activeCopyTab.value] ?? body.value;
    },
    set: (value: string) => {
        if (selected.value || activeCopyTab.value === 'shared') {
            body.value = value;
            return;
        }
        channelOverrides.value = { ...channelOverrides.value, [activeCopyTab.value]: value };
    },
});
const activeTextStatus = computed(() => {
    if (!selected.value && activeCopyTab.value === 'shared') {
        const strictestMax = composerChannels.value.length
            ? Math.min(...composerChannels.value.map((net) => props.channels[net].capabilities.maxCharacters))
            : props.capabilities.maxCharacters;
        return postText(body.value, { maxCharacters: strictestMax });
    }
    return postText(activeCopyText.value, props.channels[activeChannelKey.value].capabilities);
});
const unsendable = computed(
    () =>
        composerChannels.value.length === 0 ||
        channelEvaluations.value.some((item) => item.status.empty || item.status.over),
);
const disconnectedSelected = computed(() => disconnectedChannels(composerChannels.value, props.channels));
const allSelectedConnected = computed(
    () => composerChannels.value.length > 0 && disconnectedSelected.value.length === 0,
);
const unqueueableSelected = computed(() =>
    unqueueableChannels(composerChannels.value, props.channels, selected.value?.id),
);
const allSelectedQueueable = computed(() => allSelectedConnected.value && unqueueableSelected.value.length === 0);
const composerNextSlots = computed(() =>
    composerChannels.value.map((network) => ({
        network,
        slot: queueSlotAfter(
            props.channels[network].upcomingSlots,
            props.channels[network].heldSlots,
            selected.value?.id,
        ),
        scheduleEnabled: props.channels[network].schedule.enabled && props.channels[network].schedule.slots.length > 0,
    })),
);
const anySelectedWiremock = computed(
    () =>
        composerChannels.value.length > 0 &&
        composerChannels.value.every((network) => props.channels[network].deliveryTarget === 'wiremock'),
);
const composerChannelNames = computed(() =>
    composerChannels.value.map((network) => channelDisplayName(network)).join(' & '),
);
const composerDescription = computed(() => {
    if (selected.value?.state === 'mocked') {
        return t(
            'WireMock accepted this test; no public post was created.',
            'WireMock aceptó esta prueba; no se creó una publicación pública.',
        );
    }
    const targets = composerChannels.value.map((net) => props.channels[net].deliveryTarget);
    if (targets.some((target) => target === null)) {
        return t('Provider configuration is incomplete.', 'La configuración del proveedor está incompleta.');
    }
    if (targets.length > 0 && targets.every((target) => target === 'wiremock')) {
        return t(
            'WireMock test only; no public post will be created.',
            'Solo es una prueba de WireMock; no se creará una publicación pública.',
        );
    }
    if (targets.length > 0 && targets.every((target) => target === 'simulated')) {
        return t('Simulation only', 'Solo simulación');
    }
    return t('Public post on ', 'Publicación pública en ') + (composerChannelNames.value || networkName.value);
});
function toggleChannel(network: PublishingChannelKey, checked: boolean | 'indeterminate') {
    const isChecked = checked === true;
    const next = isChecked
        ? ALL_CHANNELS.filter((item) => item === network || selectedChannels.value.includes(item))
        : selectedChannels.value.filter((item) => item !== network);
    selectedChannels.value = next;
    if (!isChecked && activeCopyTab.value === network) {
        activeCopyTab.value = 'shared';
    }
}
function setChannelOverride(network: PublishingChannelKey, enabled: boolean) {
    if (enabled) {
        channelOverrides.value = {
            ...channelOverrides.value,
            [network]: channelOverrides.value[network] ?? body.value,
        };
    } else {
        const next = { ...channelOverrides.value };
        delete next[network];
        channelOverrides.value = next;
    }
}
/** A post is sent through its author's own connection, so only the author sends it. */
const canSend = computed(() => !selected.value || selected.value.can_publish);
const composerPanel = ref<'edit' | 'preview'>('edit');
const confirmPublish = ref(false);
const previewWhen = computed(() => (local.value ? `${local.value.replace('T', ' ')} · ${zone.value}` : undefined));
let requestKey = '';
const zone = ref(Intl.DateTimeFormat().resolvedOptions().timeZone);
const zones = [...new Set([zone.value, 'UTC', ...Intl.supportedValuesOf('timeZone')])];
const view = ref(publishingViewFromUrl(page.url));
const showCalendarModes = computed(() => calendarModes.some((mode) => mode === view.value));
watch(
    () => page.url,
    (url) => {
        view.value = publishingViewFromUrl(url);
    },
);
function queryValue(url: string, key: string): string | null {
    return new URL(url, 'http://localhost').searchParams.get(key);
}
const listView = computed<ListView>(
    () =>
        (['ideas', 'drafts', 'queue', 'published', 'attention'] as const).find(
            (candidate) => candidate === view.value,
        ) ?? 'list',
);
const entries = computed(() => postList(props.posts, listView.value));
const listTabs = computed(() => postListTabs(props.postCounts));
// A page names only the cursor next to it (`after` or `before`), so its URL stays short however
// deep the reader goes, and a reload, a shared link or the back button shows the same page.
const pageSize = 50;
// The exact number of posts in the list shown; the cursors decide which way the pager can go.
const listTotal = computed(() => {
    const counts = props.postCounts;
    const totals: Record<ListView, number> = {
        ideas: counts.ideas,
        drafts: counts.drafts,
        queue: counts.queue,
        published: counts.published,
        attention: counts.attention,
        list: counts.all,
    };
    return totals[listView.value];
});
// Reka's pagination counts pages; a keyset page only knows whether a page lies either side.
const pagerPage = computed(() => (props.prevCursor ? 2 : 1));
const pagerPages = computed(() => pagerPage.value + (props.nextCursor ? 1 : 0));
const paging = ref(false);
function showPage(key: 'after' | 'before', cursor: string) {
    if (paging.value) return;
    paging.value = true;
    const url = new URL(page.url, 'http://localhost');
    url.searchParams.delete('after');
    url.searchParams.delete('before');
    url.searchParams.set(key, cursor);
    router.get(
        url.pathname + url.search,
        {},
        { preserveState: true, preserveScroll: true, onFinish: () => (paging.value = false) },
    );
}
function nextPage() {
    if (props.nextCursor) showPage('after', props.nextCursor);
}
function previousPage() {
    if (props.prevCursor) showPage('before', props.prevCursor);
}
const showListTabs = computed(() => listTabViews.some((tab) => tab === view.value));
function listTabClass(tab: (typeof listTabViews)[number]) {
    const variant = view.value === tab ? 'outline' : 'ghost';
    return cn(buttonVariants({ variant, size: 'sm' }), 'gap-1.5');
}
function listTabLabel(tab: (typeof listTabViews)[number]) {
    const labels = {
        queue: t('Queue', 'Cola'),
        drafts: t('Drafts', 'Borradores'),
        published: t('Sent', 'Enviadas'),
        attention: t('Needs attention', 'Por revisar'),
        list: t('All posts', 'Todas'),
    };
    return labels[tab];
}
const hasLocalMetrics = computed(() => props.postCounts.measured > 0);
const insightsMetrics = computed(() => [
    {
        label: t('Posts in queue', 'Publicaciones en cola'),
        value: props.postCounts.queue,
    },
    {
        label: t('Published posts', 'Publicaciones enviadas'),
        value: props.postCounts.published,
    },
    {
        label: t('Drafts', 'Borradores'),
        value: props.postCounts.drafts,
    },
]);
const reportRows = computed(() => [
    {
        label: t('Drafts', 'Borradores'),
        value: props.postCounts.drafts,
    },
    {
        label: t('Scheduled', 'Programadas'),
        value: props.postCounts.scheduled,
    },
    {
        label: t('Queued', 'En cola'),
        value: props.postCounts.queued,
    },
    {
        label: t('Published', 'Publicadas'),
        value: props.postCounts.published,
    },
    {
        label: t('Failed', 'Fallidas'),
        value: props.postCounts.failed,
    },
    {
        label: t('Uncertain', 'Por revisar'),
        value: props.postCounts.uncertain,
    },
]);
const connectionStatus = computed(() =>
    props.connected
        ? t('Connected to ', 'Conectado a ') + networkName.value
        : t('This channel is not connected.', 'Este canal no está conectado.'),
);
const pageTitle = computed(() => {
    switch (view.value) {
        case 'ideas':
            return t('Ideas', 'Ideas');
        case 'drafts':
            return t('Drafts', 'Borradores');
        case 'media':
            return t('Media Library', 'Biblioteca de medios');
        case 'queue':
            return t('Queue', 'Cola');
        case 'published':
            return t('Published', 'Publicadas');
        case 'attention':
            return t('Needs attention', 'Por revisar');
        case 'preferences':
            return t('Preferences', 'Preferencias');
        case 'community':
            return t('Community', 'Comunidad');
        case 'inbox':
            return t('Inbox', 'Bandeja de entrada');
        case 'insights':
            return t('Insights', 'Estadísticas');
        case 'reports':
            return t('Reports', 'Informes');
        case 'week':
        case 'month':
            return t('Calendar', 'Calendario');
        default:
            return props.network === 'all'
                ? t('Posts across all channels', 'Publicaciones en todos los canales')
                : t('Posts on ', 'Publicaciones en ') + networkName.value;
    }
});
const emptyState = computed(() => {
    switch (view.value) {
        case 'ideas':
            return [
                t('No ideas yet', 'Todavía no hay ideas'),
                t('Save an idea to keep it for later.', 'Guarda una idea para retomarla después.'),
            ];
        case 'drafts':
            return [
                t('No drafts yet', 'Todavía no hay borradores'),
                t(
                    'Save a draft before connecting your profile.',
                    'Puedes guardar un borrador antes de conectar tu perfil.',
                ),
            ];
        case 'queue':
            return [
                t('Nothing in the queue', 'La cola está vacía'),
                t('Posts waiting to publish will appear here.', 'Las publicaciones pendientes aparecerán aquí.'),
            ];
        case 'published':
            return [
                t('No published posts yet', 'Todavía no hay publicaciones'),
                t('Published posts will appear here.', 'Las publicaciones enviadas aparecerán aquí.'),
            ];
        case 'attention':
            return [
                t('Nothing needs attention', 'Nada por revisar'),
                t(
                    'Posts that failed or whose result is unknown will appear here.',
                    'Las publicaciones fallidas o con resultado desconocido aparecerán aquí.',
                ),
            ];
        default:
            return [
                t('No posts yet', 'Aún no hay publicaciones'),
                t(
                    'Save a draft before connecting your profile.',
                    'Puedes guardar un borrador antes de conectar tu perfil.',
                ),
            ];
    }
});
const today = () => wallTime(Date.now() / 1000, zone.value).slice(0, 10);
const cursor = shallowRef(calendarDate(today()));
const editable = computed(
    () =>
        !selected.value ||
        (['draft', 'failed', 'cancelled', 'scheduled', 'mocked'].includes(selected.value.state) &&
            // Saving a waiting post takes it off the queue, which only who may cancel it can do.
            (selected.value.state !== 'scheduled' || selected.value.can_cancel)),
);
const dates = computed(() => plannerDates(cursor.value, view.value === 'month' ? 'month' : 'week'));
const weekdays = computed(() =>
    plannerDates(new CalendarDate(2024, 1, 7), 'week').map((date) => formatCalendarDate(date, { weekday: 'short' })),
);
const periodLabel = computed(() => {
    if (view.value === 'month') return formatCalendarDate(cursor.value, { month: 'long', year: 'numeric' });
    const first = dates.value[0];
    const last = dates.value[6];
    if (first.year === last.year && first.month === last.month) {
        return `${formatCalendarDate(first, { month: 'short' })} ${first.day} – ${last.day}, ${last.year}`;
    }
    return `${formatCalendarDate(first, { month: 'short', day: 'numeric' })} – ${formatCalendarDate(last, { month: 'short', day: 'numeric', year: 'numeric' })}`;
});
const todayDate = computed(() => calendarDate(today()));
const calendar = computed(() => {
    const days = new Map<string, Entry[]>();
    for (const entry of props.posts) {
        if (!entry.due_at || entry.state === 'cancelled' || entry.idea) continue;
        const day = wallTime(entry.due_at, zone.value).slice(0, 10);
        if (!days.has(day)) days.set(day, []);
        days.get(day)?.push(entry);
    }
    for (const dayEntries of days.values()) dayEntries.sort((left, right) => (left.due_at ?? 0) - (right.due_at ?? 0));
    return days;
});
const dayTotals = computed(() => new Map((props.calendar?.days ?? []).map((day) => [day.day, day.total])));
const hasVisibleCalendarEntries = computed(() => dates.value.some((date) => dayTotals.value.has(date.toString())));
// Days whose posts the week view could not all list; the page names them and how many it left out.
const partialDays = computed(() =>
    dates.value.flatMap((date) => {
        const total = dayTotals.value.get(date.toString()) ?? 0;
        const shown = calendar.value.get(date.toString())?.length ?? 0;
        return total > shown ? [{ date, total, shown }] : [];
    }),
);
// The calendar asks the server for exactly the visible days, in the reader's own time zone. It
// also watches the URL, so a link or a back step that drops the window loads it again, and a
// newer request cancels an older one that has not answered yet.
const calendarLoading = ref(false);
let calendarRequest: { cancel: () => void } | undefined;
watch(
    () =>
        view.value === 'week' || view.value === 'month'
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
                onStart: () => (calendarLoading.value = true),
                onFinish: () => {
                    // A cancelled request finishes after its replacement started; leave that one be.
                    if (calendarRequest !== mine) return;
                    calendarLoading.value = false;
                    calendarRequest = undefined;
                },
            },
        );
    },
    { immediate: true },
);
function move(n: number) {
    cursor.value = movePlannerDate(cursor.value, view.value === 'month' ? 'month' : 'week', n);
}
function createAtLocalTime(value: string) {
    editor(undefined, value.slice(0, 10));
    local.value = value;
}
// A month cell lists this many posts; the rest open in the week view.
const monthDayLimit = 3;
const undated = computed(() => undatedDrafts(props.posts));
const undatedTotal = computed(() => props.calendar?.undated ?? undated.value.length);
function previewOf(day: CalendarDate) {
    const key = day.toString();
    return dayPreview(calendar.value.get(key) ?? [], monthDayLimit, dayTotals.value.get(key));
}
function showWeekOf(day: CalendarDate) {
    cursor.value = day;
    setView('week');
}
function goToday() {
    cursor.value = todayDate.value;
}
function setView(next: PublishingView) {
    // A calendar view asks for its window in the same visit, so switching never shows it empty.
    const window =
        next === 'week' || next === 'month'
            ? { ...calendarWindow(plannerDates(cursor.value, next), zone.value), zone: zone.value }
            : {};
    router.get(
        '/w/' + props.activeWorkspace.id + '/publishing',
        { view: next, network: props.network, ...window },
        { preserveState: true, preserveScroll: true },
    );
}
function setNetwork(next: PublishingNetworkFilter) {
    const window =
        view.value === 'week' || view.value === 'month'
            ? { ...calendarWindow(plannerDates(cursor.value, view.value), zone.value), zone: zone.value }
            : {};
    router.get(
        '/w/' + props.activeWorkspace.id + '/publishing',
        { view: view.value, network: next, ...window },
        { preserveState: true, preserveScroll: true },
    );
}
function formatCalendarDate(date: CalendarDate, options: Intl.DateTimeFormatOptions) {
    return new Intl.DateTimeFormat(t('en-US', 'es-ES'), { ...options, timeZone: 'UTC' }).format(date.toDate('UTC'));
}
function isInCurrentMonth(date: CalendarDate) {
    return view.value !== 'month' || (date.year === cursor.value.year && date.month === cursor.value.month);
}
function isToday(date: CalendarDate) {
    return date.compare(todayDate.value) === 0;
}
function calendarDate(value: string) {
    const [year, month, day] = value.split('-').map(Number);
    return new CalendarDate(year, month, day);
}
function label(state: string) {
    const labels: Record<string, [string, string]> = {
        ideas: ['Ideas', 'Ideas'],
        media: ['Media', 'Imágenes'],
        draft: ['Draft', 'Borrador'],
        drafts: ['Drafts', 'Borradores'],
        queue: ['Queue', 'Cola'],
        scheduled: ['Scheduled', 'Programada'],
        published: ['Published', 'Publicada'],
        mocked: ['WireMock test', 'Prueba WireMock'],
        queued: ['Queued', 'En cola'],
        publishing: ['Publishing', 'Enviando'],
        failed: ['Failed', 'Fallida'],
        uncertain: ['Check network', 'Revisar en la red'],
        cancelled: ['Cancelled', 'Cancelada'],
        list: ['List', 'Lista'],
        week: ['Week', 'Semana'],
        month: ['Month', 'Mes'],
    };
    const translation = labels[state];
    return translation ? t(...translation) : state.charAt(0).toUpperCase() + state.slice(1);
}
function errorText(value: string) {
    const text = deliveryError(value);
    return text ? t(...text) : value;
}
function editor(entry?: Entry, day?: string, hour?: number) {
    selected.value = entry;
    mediaId.value = entry?.media_id ?? undefined;
    requestKey = crypto.randomUUID();
    error.value = '';
    composerPanel.value = 'edit';
    activeCopyTab.value = 'shared';
    channelOverrides.value = {};
    selectedChannels.value = entry
        ? [entry.network]
        : props.network === 'all'
          ? ['linkedin', 'threads']
          : [props.network];
    body.value = entry?.body ?? '';
    local.value = entry?.due_at
        ? wallTime(entry.due_at, zone.value)
        : day
          ? `${day}T${String(hour ?? 9).padStart(2, '0')}:00`
          : '';
    open.value = true;
}
function publishNow() {
    if (anyChannelConfirmsPublish(composerChannels.value, props.channels)) confirmPublish.value = true;
    else void submit('publish');
}
function createFromSlot(day: string, hour: number) {
    editor(undefined, day, hour);
}
function editEntry(id: string) {
    const entry = props.posts.find((item) => item.id === id);
    if (entry) editor(entry);
}
function refresh() {
    refreshPublishingData((options) => router.reload(options));
}
let timer: ReturnType<typeof setInterval>;
onMounted(() => {
    timer = setInterval(() => {
        if (!open.value && !document.hidden && props.postCounts.queue > 0) refresh();
    }, 15000);
});
onUnmounted(() => clearInterval(timer));
async function submit(action: string) {
    if (busy.value) return;
    const due = instant(local.value, zone.value);
    error.value = '';
    if (action === 'schedule' && (!due || due * 1000 <= Date.now())) {
        error.value = t('Choose an unambiguous future time.', 'Elige una hora futura sin ambigüedad.');
        return;
    }
    if (
        action === 'disconnect' &&
        !window.confirm(
            t('Disconnect and cancel pending posts?', '¿Desconectar y cancelar las publicaciones pendientes?'),
        )
    )
        return;
    if (action === 'delete' && !window.confirm(t('Delete this draft?', '¿Eliminar el borrador?'))) return;
    busy.value = true;
    try {
        const isConnectionAction = ['connect', 'disconnect'].includes(action);
        let result: { next?: string; path?: string };
        if (isConnectionAction) {
            const targetNetwork = props.network === 'threads' ? 'threads' : 'linkedin';
            const data: Record<string, string | number | null> = {
                action,
                zone: zone.value,
                request_key: requestKey,
                driver: props.driver,
            };
            result = await submitPublishingRequest(
                (payload) => post(base.value + action + '?network=' + targetNetwork, payload, props.csrfToken),
                data,
                props.deliveryTarget,
            );
        } else if (selected.value) {
            const entryNetwork = selected.value.network;
            const channelMeta = props.channels[entryNetwork];
            const data: Record<string, string | number | null> = {
                action,
                body: body.value,
                zone: zone.value,
                request_key: requestKey,
                driver: channelMeta.driver,
                id: selected.value.id,
                revision: selected.value.revision,
                media_id: mediaId.value ?? null,
            };
            if (due) data.due = due;
            result = await submitPublishingRequest(
                (payload) => post(base.value + 'posts?network=' + entryNetwork, payload, props.csrfToken),
                data,
                channelMeta.deliveryTarget,
            );
        } else {
            result = await post(
                base.value + 'posts/batch',
                {
                    action,
                    body: body.value,
                    zone: zone.value,
                    request_key: requestKey,
                    media_id: mediaId.value ?? null,
                    due: due ?? null,
                    channels: composerChannels.value.map((network) => ({
                        network,
                        body: channelOverrides.value[network] !== undefined ? channelOverrides.value[network] : null,
                        driver: props.channels[network].driver,
                        expected_delivery_target: props.channels[network].deliveryTarget,
                    })),
                },
                props.csrfToken,
            );
        }
        if (result.next) {
            window.location.assign(result.next);
            return;
        }
        if (action === 'schedule') cursor.value = calendarDate(local.value.slice(0, 10));
        if (!isConnectionAction) open.value = false;
        if (action === 'idea') setView('ideas');
        else if (action === 'save') setView('drafts');
        else if (action === 'queue') setView('queue');
        else if (action === 'publish') setView('queue');
        else if (action === 'schedule') setView('week');
        else refresh();
    } catch (reason) {
        const batchDetail = reason instanceof RequestError ? formatBatchErrors(reason.body) : null;
        error.value =
            batchDetail ??
            (reason instanceof RequestError && reason.status === 403
                ? t(
                      'Only its author can send this post, and only its author or an owner can cancel or delete it.',
                      'Solo su autor puede enviar esta publicación, y solo su autor o un propietario pueden cancelarla o eliminarla.',
                  )
                : t(
                      'Could not confirm the change. Refresh before retrying.',
                      'No se pudo confirmar el cambio. Actualiza antes de reintentar.',
                  ));
    } finally {
        busy.value = false;
    }
}
</script>
<template>
    <WorkspaceShell :title="pageTitle">
        <template #toolbar
            ><Button size="sm" @click="editor()"><Plus />{{ t('New post', 'Nueva publicación') }}</Button></template
        >
        <section class="flex flex-wrap items-center justify-between gap-4">
            <div>
                <h1 class="text-2xl font-semibold tracking-tight">
                    {{ pageTitle }}
                </h1>
                <p class="mt-1 text-sm text-muted-foreground">
                    {{ activeWorkspace.name }} ·
                    {{
                        driver === 'simulated'
                            ? t('Simulation · nothing is sent', 'Simulación · sin envíos reales')
                            : driver === 'disabled'
                              ? t('Drafts only', 'Solo borradores')
                              : t('Public visibility', 'Visibilidad pública')
                    }}
                </p>
            </div>
            <div v-if="network === 'all'" class="flex flex-wrap items-center gap-2">
                <Badge v-for="ch in ALL_CHANNELS" :key="ch" :variant="channels[ch].connected ? 'secondary' : 'outline'">
                    {{ channelDisplayName(ch) }} ·
                    {{ channels[ch].connected ? t('Connected', 'Conectado') : t('Not connected', 'Sin conectar') }}
                </Badge>
            </div>
            <Button
                v-else-if="driver !== 'disabled'"
                variant="outline"
                :disabled="busy"
                @click="submit(connected ? 'disconnect' : 'connect')"
                >{{
                    connected
                        ? t('Disconnect', 'Desconectar')
                        : driver === 'simulated'
                          ? t('Connect simulator', 'Conectar simulador')
                          : t('Connect ', 'Conectar ') + networkName
                }}</Button
            >
        </section>
        <p v-if="error && !open" role="alert">{{ error }}</p>
        <div
            v-if="view !== 'media' && view !== 'preferences'"
            class="flex flex-wrap items-center justify-between gap-3 border-b pb-3"
        >
            <nav
                v-if="showListTabs"
                :aria-label="t('Post lists', 'Listas de publicaciones')"
                class="-mx-1 max-w-full overflow-x-auto px-1"
            >
                <div class="flex w-max rounded-lg bg-muted p-1 text-foreground">
                    <Link
                        v-for="tab in listTabs"
                        :key="tab.view"
                        :href="`/w/${activeWorkspace.id}/publishing?view=${tab.view}&network=${network}`"
                        preserve-state
                        preserve-scroll
                        :aria-current="view === tab.view ? 'page' : undefined"
                        :class="listTabClass(tab.view)"
                        >{{ listTabLabel(tab.view)
                        }}<span class="text-xs text-muted-foreground tabular-nums">{{ tab.count }}</span></Link
                    >
                </div>
            </nav>
            <div v-else-if="view === 'week' || view === 'month'" class="flex min-w-0 flex-wrap items-center gap-1">
                <Button size="icon" variant="ghost" :aria-label="t('Previous', 'Anterior')" @click="move(-1)">
                    <ChevronLeft />
                </Button>
                <span data-testid="calendar-period" aria-live="polite" class="min-w-0 px-1 text-sm font-medium sm:px-2">
                    {{ periodLabel }}
                </span>
                <Button size="icon" variant="ghost" :aria-label="t('Next', 'Siguiente')" @click="move(1)">
                    <ChevronRight />
                </Button>
                <Button variant="outline" size="sm" @click="goToday">{{ t('Today', 'Hoy') }}</Button>
            </div>
            <div class="flex flex-wrap items-center gap-2 sm:ml-auto sm:justify-end">
                <div
                    class="flex flex-wrap rounded-lg bg-muted p-1 text-foreground"
                    role="group"
                    :aria-label="t('Channel filter', 'Filtro de canales')"
                >
                    <Button
                        v-for="option in networkFilterOptions"
                        :key="option.value"
                        :variant="network === option.value ? 'outline' : 'ghost'"
                        size="sm"
                        :aria-pressed="network === option.value"
                        @click="setNetwork(option.value)"
                        >{{ option.label() }}</Button
                    >
                </div>
                <div v-if="showCalendarModes" class="flex flex-wrap rounded-lg bg-muted p-1 text-foreground">
                    <Button
                        v-for="mode in calendarModes"
                        :key="mode"
                        :variant="view === mode ? 'outline' : 'ghost'"
                        size="sm"
                        :aria-pressed="view === mode"
                        @click="setView(mode)"
                        >{{ label(mode) }}</Button
                    >
                </div>
                <NativeSelect v-model="zone" class="max-w-full" :aria-label="t('Time zone', 'Zona horaria')">
                    <NativeSelectOption v-for="item in zones" :key="item" :value="item">{{ item }}</NativeSelectOption>
                </NativeSelect>
            </div>
        </div>
        <MediaLibrary
            v-if="view === 'media'"
            :path="mediaBase"
            :csrf="csrfToken"
            :refresh="mediaRefresh"
            :invalidate="invalidateMedia"
        />
        <div v-else-if="view === 'preferences'" class="grid gap-8">
            <PublishingPreferences
                :schedule="schedule"
                :workspace-id="activeWorkspace.id"
                :network="network === 'threads' ? 'threads' : 'linkedin'"
            />
            <AccountSharing
                :accounts="accounts"
                :requests="accountShares"
                :workspace-id="activeWorkspace.id"
                :csrf="csrfToken"
                :owner="activeWorkspace.role === 'owner'"
            />
            <WorkspaceSharing
                :transfers="transfers"
                :workspace-id="activeWorkspace.id"
                :csrf="csrfToken"
                :owner="activeWorkspace.role === 'owner'"
            />
        </div>
        <section v-else-if="view === 'community'" class="grid gap-4">
            <article>
                <Card>
                    <CardHeader>
                        <CardTitle as="h2">{{ t('Community activity', 'Actividad de la comunidad') }}</CardTitle>
                        <CardDescription>{{ t('Activity for ', 'Actividad para ') + networkName }}</CardDescription>
                    </CardHeader>
                    <CardContent class="grid gap-4">
                        <p role="status" class="text-sm">
                            <Badge :variant="connected ? 'secondary' : 'outline'">{{ connectionStatus }}</Badge>
                        </p>
                        <Empty>
                            <EmptyHeader>
                                <EmptyTitle as="h3">{{
                                    t('No community activity', 'No hay actividad de comunidad')
                                }}</EmptyTitle>
                                <EmptyDescription>{{
                                    connected
                                        ? t(
                                              'This connection does not provide comments or replies here.',
                                              'Esta conexión no proporciona comentarios ni respuestas aquí.',
                                          )
                                        : t(
                                              'Connect this channel to check for activity.',
                                              'Conecta este canal para revisar su actividad.',
                                          )
                                }}</EmptyDescription>
                            </EmptyHeader>
                        </Empty>
                    </CardContent>
                </Card>
            </article>
        </section>
        <section v-else-if="view === 'inbox'" class="grid gap-4">
            <article>
                <Card>
                    <CardHeader>
                        <CardTitle as="h2">{{ t('Conversations', 'Conversaciones') }}</CardTitle>
                        <CardDescription>{{ t('Messages for ', 'Mensajes para ') + networkName }}</CardDescription>
                    </CardHeader>
                    <CardContent class="grid gap-4">
                        <p role="status" class="text-sm">
                            <Badge :variant="connected ? 'secondary' : 'outline'">{{ connectionStatus }}</Badge>
                        </p>
                        <Empty>
                            <EmptyHeader>
                                <EmptyTitle as="h3">{{
                                    t('No conversations yet', 'Todavía no hay conversaciones')
                                }}</EmptyTitle>
                                <EmptyDescription>{{
                                    connected
                                        ? t(
                                              'This connection does not provide inbox messages here.',
                                              'Esta conexión no proporciona mensajes de bandeja aquí.',
                                          )
                                        : t(
                                              'Connect this channel to check for messages.',
                                              'Conecta este canal para revisar mensajes.',
                                          )
                                }}</EmptyDescription>
                            </EmptyHeader>
                        </Empty>
                    </CardContent>
                </Card>
            </article>
        </section>
        <section v-else-if="view === 'insights'" class="grid min-w-0 gap-4 @lg/main:grid-cols-2">
            <article>
                <Card class="h-full">
                    <CardHeader>
                        <CardTitle as="h2">{{ t('Publishing activity', 'Actividad de publicación') }}</CardTitle>
                        <CardDescription>{{
                            t('Historical totals for ', 'Totales históricos para ') + networkName
                        }}</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <Empty v-if="!hasLocalMetrics">
                            <EmptyHeader>
                                <EmptyTitle as="h3">{{
                                    t('No publishing data yet', 'Todavía no hay datos de publicación')
                                }}</EmptyTitle>
                                <EmptyDescription>{{
                                    t(
                                        'Metrics appear when this channel has posts.',
                                        'Las métricas aparecerán cuando este canal tenga publicaciones.',
                                    )
                                }}</EmptyDescription>
                            </EmptyHeader>
                        </Empty>
                        <dl v-else class="grid gap-4 sm:grid-cols-2">
                            <div v-for="metric in insightsMetrics" :key="metric.label" class="rounded-md border p-3">
                                <dt class="text-sm text-muted-foreground">{{ metric.label }}</dt>
                                <dd class="mt-1 text-2xl font-semibold tabular-nums">{{ metric.value }}</dd>
                            </div>
                        </dl>
                    </CardContent>
                </Card>
            </article>
            <article>
                <Card class="h-full">
                    <CardHeader>
                        <CardTitle as="h2">{{ t('Engagement', 'Participación') }}</CardTitle>
                        <CardDescription>{{
                            t('External engagement results', 'Resultados de participación externa')
                        }}</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <Empty>
                            <EmptyHeader>
                                <EmptyTitle as="h3">{{
                                    t('Engagement data unavailable', 'Datos de participación no disponibles')
                                }}</EmptyTitle>
                                <EmptyDescription>{{
                                    t(
                                        'This channel connection does not provide likes, comments, or reach data here.',
                                        'Esta conexión no proporciona datos de reacciones, comentarios ni alcance aquí.',
                                    )
                                }}</EmptyDescription>
                            </EmptyHeader>
                        </Empty>
                    </CardContent>
                </Card>
            </article>
        </section>
        <section v-else-if="view === 'reports'" class="grid gap-4">
            <article>
                <Card>
                    <CardHeader>
                        <CardTitle as="h2">{{ t('Post outcomes', 'Resultados de publicaciones') }}</CardTitle>
                        <CardDescription>{{
                            t(
                                'Counts from this workspace and channel only.',
                                'Conteos de este espacio y canal únicamente.',
                            )
                        }}</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <Empty v-if="!hasLocalMetrics">
                            <EmptyHeader>
                                <EmptyTitle as="h3">{{
                                    t('No report data yet', 'Todavía no hay datos para informes')
                                }}</EmptyTitle>
                                <EmptyDescription>{{
                                    t(
                                        'Post outcomes will appear when this channel has activity.',
                                        'Los resultados aparecerán cuando este canal tenga actividad.',
                                    )
                                }}</EmptyDescription>
                            </EmptyHeader>
                        </Empty>
                        <Table v-else>
                            <TableCaption>
                                {{ t('Post outcome counts for ', 'Conteos de resultados para ') + networkName }}
                            </TableCaption>
                            <TableHeader>
                                <TableRow>
                                    <TableHead scope="col">{{ t('State', 'Estado') }}</TableHead>
                                    <TableHead scope="col" class="text-right">{{
                                        t('Posts', 'Publicaciones')
                                    }}</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                <TableRow v-for="row in reportRows" :key="row.label">
                                    <TableCell>{{ row.label }}</TableCell>
                                    <TableCell class="text-right tabular-nums">{{ row.value }}</TableCell>
                                </TableRow>
                            </TableBody>
                        </Table>
                    </CardContent>
                </Card>
            </article>
        </section>
        <section
            v-else-if="view === 'week' || view === 'month'"
            class="grid min-w-0 gap-4 2xl:grid-cols-[minmax(0,1fr)_16rem]"
        >
            <div class="min-w-0" :aria-busy="calendarLoading">
                <p v-if="calendarLoading" class="mb-2 text-sm text-muted-foreground" role="status">
                    {{ t('Loading this period…', 'Cargando este período…') }}
                </p>
                <p v-else-if="!hasVisibleCalendarEntries" class="mb-2 text-sm text-muted-foreground" role="status">
                    {{ t('No scheduled posts in this period.', 'No hay publicaciones programadas en este período.') }}
                </p>
                <ul
                    v-if="view === 'week' && partialDays.length"
                    class="mb-2 grid gap-1 text-sm text-muted-foreground"
                    :aria-label="t('Days not fully listed', 'Días no listados del todo')"
                >
                    <li v-for="day in partialDays" :key="day.date.toString()">
                        {{
                            t(
                                `${formatCalendarDate(day.date, { dateStyle: 'full' })}: showing the first ${day.shown} of ${day.total} posts.`,
                                `${formatCalendarDate(day.date, { dateStyle: 'full' })}: se muestran las primeras ${day.shown} de ${day.total} publicaciones.`,
                            )
                        }}
                    </li>
                    <li>
                        <Button variant="link" size="sm" class="h-auto p-0" @click="setView('list')">{{
                            t(
                                'Open All posts to see every post, page by page',
                                'Abrir Todas para ver cada publicación, página a página',
                            )
                        }}</Button>
                    </li>
                </ul>
                <PublishingWeekCalendar
                    v-if="view === 'week'"
                    :dates="dates"
                    :entries="entries"
                    :zone="zone"
                    :network-name="networkName"
                    :state-label="label"
                    @create="createFromSlot"
                    @edit="editEntry"
                />
                <template v-else>
                    <div class="mb-1 grid grid-cols-7 gap-px" aria-hidden="true">
                        <div
                            v-for="weekday in weekdays"
                            :key="weekday"
                            class="min-w-0 p-1 text-center text-xs text-muted-foreground"
                        >
                            {{ weekday }}
                        </div>
                    </div>
                    <div
                        class="grid grid-cols-7 gap-px overflow-hidden rounded-lg border bg-border"
                        role="region"
                        :aria-label="t('Monthly publishing calendar', 'Calendario mensual de publicaciones')"
                    >
                        <div
                            v-for="day in dates"
                            :key="day.toString()"
                            class="flex min-h-20 min-w-0 flex-col gap-1 bg-background p-1 sm:min-h-24 sm:p-2"
                        >
                            <Button
                                variant="ghost"
                                size="xs"
                                class="h-auto w-fit justify-start px-1 text-left font-normal sm:text-sm"
                                :class="
                                    cn(
                                        isToday(day) && 'font-bold text-brand-red-text',
                                        !isToday(day) && isInCurrentMonth(day) && 'text-foreground',
                                        !isToday(day) && !isInCurrentMonth(day) && 'text-muted-foreground',
                                    )
                                "
                                :aria-current="isToday(day) ? 'date' : undefined"
                                @click="editor(undefined, day.toString())"
                            >
                                {{ formatCalendarDate(day, { weekday: 'short', day: 'numeric' })
                                }}<span class="sr-only">, {{ formatCalendarDate(day, { dateStyle: 'full' }) }}</span>
                            </Button>
                            <button
                                v-for="entry in previewOf(day).shown"
                                :key="entry.id"
                                type="button"
                                class="block w-full min-w-0 overflow-hidden rounded bg-primary/10 px-1 py-1 text-left text-xs text-foreground hover:bg-primary/15 focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
                                @click="editor(entry)"
                            >
                                <span class="sr-only">{{ formatCalendarDate(day, { dateStyle: 'full' }) }}, </span>
                                <span class="flex min-w-0 items-center gap-1">
                                    <span class="truncate"
                                        >{{ wallTime(entry.due_at!, zone).slice(11) }} · {{ label(entry.state) }}</span
                                    >
                                    <span class="shrink-0 rounded bg-primary/15 px-1 text-[10px] font-medium">{{
                                        channelDisplayName(entry.network)
                                    }}</span>
                                </span>
                                <span class="block truncate text-foreground">{{ entry.body }}</span>
                            </button>
                            <Button
                                v-if="previewOf(day).more"
                                variant="ghost"
                                size="xs"
                                class="w-fit justify-start px-1 text-muted-foreground"
                                @click="showWeekOf(day)"
                            >
                                {{ t('+{n} more', '+{n} más').replace('{n}', String(previewOf(day).more))
                                }}<span class="sr-only">{{
                                    t(
                                        ` posts on ${formatCalendarDate(day, { dateStyle: 'full' })}; open the week`,
                                        ` publicaciones el ${formatCalendarDate(day, { dateStyle: 'full' })}; abrir la semana`,
                                    )
                                }}</span>
                            </Button>
                            <Button
                                variant="ghost"
                                size="icon-xs"
                                class="mt-auto self-start text-muted-foreground"
                                :aria-label="
                                    t('Create draft for ', 'Crear borrador para ') +
                                    formatCalendarDate(day, { dateStyle: 'full' })
                                "
                                @click="editor(undefined, day.toString())"
                            >
                                <Plus />
                            </Button>
                        </div>
                    </div>
                </template>
            </div>
            <aside class="grid content-start gap-2" :aria-label="t('Drafts without a date', 'Borradores sin fecha')">
                <h2 class="text-sm font-semibold">
                    {{ t('Drafts without a date', 'Borradores sin fecha') }}
                    <span class="font-normal text-muted-foreground tabular-nums">{{ undatedTotal }}</span>
                </h2>
                <p v-if="!undatedTotal" class="text-sm text-muted-foreground">
                    {{
                        t(
                            'Every draft has a time. New drafts without one appear here.',
                            'Todos los borradores tienen hora. Los nuevos sin hora aparecerán aquí.',
                        )
                    }}
                </p>
                <p v-else-if="undatedTotal > undated.length" class="text-xs text-muted-foreground">
                    {{
                        t(
                            `The newest ${undated.length} are listed; Drafts has all ${undatedTotal}.`,
                            `Se listan los ${undated.length} más recientes; Borradores tiene los ${undatedTotal}.`,
                        )
                    }}
                    <Button variant="link" size="sm" class="h-auto p-0 text-xs" @click="setView('drafts')">{{
                        t('Open Drafts', 'Abrir Borradores')
                    }}</Button>
                </p>
                <ul v-if="undated.length" class="grid max-h-[28rem] gap-1 overflow-y-auto">
                    <li v-for="entry in undated" :key="entry.id">
                        <button
                            type="button"
                            class="w-full rounded-md border bg-background px-2 py-1.5 text-left text-sm hover:bg-muted"
                            :aria-label="t('Open draft: ', 'Abrir borrador: ') + entry.body"
                            @click="editor(entry)"
                        >
                            <Badge variant="outline" class="mb-1 text-[10px]">{{
                                channelDisplayName(entry.network)
                            }}</Badge>
                            <span class="line-clamp-2 break-words">{{ entry.body }}</span>
                        </button>
                    </li>
                </ul>
            </aside>
        </section>
        <PublishingQueue
            v-else-if="view === 'queue'"
            :entries="entries"
            :slots="prevCursor || network === 'all' ? [] : upcomingSlots"
            :held="network === 'all' ? [] : heldSlots"
            :zone="zone"
            :schedule-enabled="network === 'all' ? true : schedule.enabled && schedule.slots.length > 0"
            :preferences-href="`/w/${activeWorkspace.id}/publishing?view=preferences&network=${network === 'threads' ? 'threads' : 'linkedin'}`"
            :state-label="label"
            :error-label="errorText"
            @create="createAtLocalTime"
            @edit="editEntry"
        />
        <div v-else class="grid min-w-0 gap-3">
            <p v-if="view === 'attention' && entries.length" class="text-sm text-muted-foreground">
                {{
                    t(
                        'A failed post can be edited and scheduled again. When the result is unknown, check the network first: the Hub never sends it again on its own.',
                        'Una publicación fallida se puede editar y volver a programar. Si el resultado es desconocido, revisa primero la red: el Hub nunca la vuelve a enviar por su cuenta.',
                    )
                }}
            </p>
            <button
                v-for="entry in entries"
                :key="entry.id"
                class="flex w-full min-w-0 items-center justify-between gap-3 rounded-lg border p-4 text-left hover:bg-muted/50"
                @click="editor(entry)"
            >
                <span class="min-w-0 flex-1"
                    ><span class="block truncate font-medium">{{ entry.body }}</span>
                    <span class="text-xs text-muted-foreground"
                        >{{ entry.due_at ? wallTime(entry.due_at, zone).replace('T', ' ') : '—' }}
                        {{ entry.driver === 'simulated' ? t('· Simulation', '· Simulación') : '' }}
                        {{ entry.error ? `· ${errorText(entry.error)}` : '' }}
                        {{ entry.mine ? '' : t(`· By ${entry.author}`, `· De ${entry.author}`) }}
                        {{ entry.external_id }}</span
                    ></span
                >
                <span class="flex shrink-0 flex-wrap items-center gap-2">
                    <Badge variant="outline">{{ channelDisplayName(entry.network) }}</Badge>
                    <Badge v-if="entry.visibility === 'private'" variant="outline">{{ t('Private', 'Privada') }}</Badge>
                    <Badge :variant="entry.state === 'failed' ? 'destructive' : 'secondary'">{{
                        entry.idea ? t('Idea', 'Idea') : label(entry.state)
                    }}</Badge>
                </span>
            </button>
            <Empty v-if="!entries.length" class="rounded-xl border">
                <EmptyHeader>
                    <EmptyTitle as="h2">{{ emptyState[0] }}</EmptyTitle>
                    <EmptyDescription>{{ emptyState[1] }}</EmptyDescription>
                </EmptyHeader>
            </Empty>
        </div>
        <nav
            v-if="
                ['list', 'ideas', 'drafts', 'published', 'attention', 'queue'].includes(view) &&
                (prevCursor || nextCursor)
            "
            class="flex flex-wrap items-center justify-end gap-2"
            :aria-label="t('Post pages', 'Páginas de publicaciones')"
        >
            <Pagination
                :page="pagerPage"
                :total="pagerPages * pageSize"
                :items-per-page="pageSize"
                :disabled="busy || paging"
                class="mx-0 w-auto justify-end"
                @update:page="(target: number) => (target > pagerPage ? nextPage() : previousPage())"
            >
                <PaginationContent>
                    <PaginationPrevious size="sm">
                        <ChevronLeft data-icon="inline-start" />{{ t('Previous page', 'Página anterior') }}
                    </PaginationPrevious>
                    <span class="px-2 text-sm text-muted-foreground tabular-nums" aria-live="polite">{{
                        t(
                            `Showing ${posts.length} of ${listTotal} posts`,
                            `Se muestran ${posts.length} de ${listTotal} publicaciones`,
                        )
                    }}</span>
                    <PaginationNext size="sm">
                        {{ t('Next page', 'Página siguiente') }}<ChevronRight data-icon="inline-end" />
                    </PaginationNext>
                </PaginationContent>
            </Pagination>
        </nav>
        <Dialog v-model:open="open"
            ><DialogContent class="flex max-h-[92dvh] flex-col gap-0 p-0 sm:max-w-5xl">
                <DialogHeader class="border-b p-4 pr-12"
                    ><DialogTitle>{{
                        selected
                            ? selected.idea
                                ? t('Idea', 'Idea')
                                : label(selected.state)
                            : t('New post', 'Nueva publicación')
                    }}</DialogTitle>
                    <DialogDescription>{{ composerDescription }} · {{ zone }}</DialogDescription></DialogHeader
                >
                <div
                    class="flex gap-1 border-b px-4 py-2 lg:hidden"
                    role="group"
                    :aria-label="t('Composer panels', 'Paneles del editor')"
                >
                    <Button
                        v-for="panel in ['edit', 'preview'] as const"
                        :key="panel"
                        size="sm"
                        :variant="composerPanel === panel ? 'outline' : 'ghost'"
                        :class="cn(composerPanel === panel && 'font-semibold')"
                        :aria-pressed="composerPanel === panel"
                        @click="composerPanel = panel"
                        >{{ panel === 'edit' ? t('Edit', 'Editar') : t('Preview', 'Vista previa') }}</Button
                    >
                </div>
                <div class="grid min-h-0 flex-1 overflow-y-auto lg:grid-cols-[minmax(0,1.85fr)_minmax(0,1fr)]">
                    <div :class="cn('grid content-start gap-4 p-4', composerPanel !== 'edit' && 'hidden lg:grid')">
                        <fieldset v-if="!selected" class="grid gap-2">
                            <legend class="text-sm font-medium">
                                {{ t('Channels', 'Canales') }}
                            </legend>
                            <div class="flex flex-wrap gap-3">
                                <label
                                    v-for="ch in ALL_CHANNELS"
                                    :key="ch"
                                    class="flex cursor-pointer items-center gap-2 rounded-md border px-3 py-2 text-sm hover:bg-muted/50"
                                    :class="cn(selectedChannels.includes(ch) && 'border-primary bg-primary/5')"
                                >
                                    <Checkbox
                                        :model-value="selectedChannels.includes(ch)"
                                        :aria-label="channelDisplayName(ch)"
                                        @update:model-value="toggleChannel(ch, $event)"
                                    />
                                    <span class="font-medium">{{ channelDisplayName(ch) }}</span>
                                    <Badge
                                        :variant="channels[ch].connected ? 'secondary' : 'outline'"
                                        class="text-[11px]"
                                    >
                                        {{
                                            channels[ch].connected
                                                ? t('Connected', 'Conectado')
                                                : t('Not connected', 'Sin conectar')
                                        }}
                                    </Badge>
                                </label>
                            </div>
                            <p v-if="!selectedChannels.length" class="text-xs text-brand-destructive-text">
                                {{ t('Select at least one channel.', 'Selecciona al menos un canal.') }}
                            </p>
                        </fieldset>
                        <div v-else class="flex items-center gap-2 text-sm">
                            <Badge variant="outline">{{ channelDisplayName(selected.network) }}</Badge>
                        </div>

                        <div
                            v-if="!selected && selectedChannels.length > 1"
                            class="flex flex-wrap items-center gap-1 rounded-lg bg-muted p-1"
                            role="tablist"
                            :aria-label="t('Copy per channel', 'Texto por canal')"
                        >
                            <Button
                                type="button"
                                size="sm"
                                role="tab"
                                :variant="activeCopyTab === 'shared' ? 'outline' : 'ghost'"
                                :aria-selected="activeCopyTab === 'shared'"
                                @click="activeCopyTab = 'shared'"
                            >
                                {{ t('Shared', 'Compartido') }}
                            </Button>
                            <Button
                                v-for="evaluation in channelEvaluations"
                                :key="evaluation.network"
                                type="button"
                                size="sm"
                                role="tab"
                                :variant="activeCopyTab === evaluation.network ? 'outline' : 'ghost'"
                                :aria-selected="activeCopyTab === evaluation.network"
                                class="gap-1.5"
                                @click="activeCopyTab = evaluation.network"
                            >
                                {{ channelDisplayName(evaluation.network) }}
                                <span
                                    v-if="evaluation.status.over"
                                    class="rounded bg-destructive/15 px-1 text-[10px] font-medium text-brand-destructive-text"
                                >
                                    {{ evaluation.status.count }}/{{ evaluation.status.max }}
                                </span>
                                <span
                                    v-else-if="evaluation.customized"
                                    class="rounded bg-primary/15 px-1 text-[10px] font-medium"
                                >
                                    {{ t('Custom', 'Propio') }}
                                </span>
                            </Button>
                        </div>

                        <div
                            v-if="!selected && activeCopyTab !== 'shared'"
                            class="flex flex-wrap items-center justify-between gap-2 rounded-md border bg-muted/30 px-3 py-2 text-xs"
                        >
                            <span>
                                {{
                                    activeTabCustomized
                                        ? t(
                                              `Using custom copy for ${channelDisplayName(activeCopyTab)}.`,
                                              `Usando texto personalizado para ${channelDisplayName(activeCopyTab)}.`,
                                          )
                                        : t(
                                              `Using shared copy for ${channelDisplayName(activeCopyTab)}. Type below or customize to tailor it.`,
                                              `Usando texto compartido para ${channelDisplayName(activeCopyTab)}. Escribe abajo o personalízalo.`,
                                          )
                                }}
                            </span>
                            <Button
                                type="button"
                                size="xs"
                                variant="outline"
                                @click="setChannelOverride(activeCopyTab, !activeTabCustomized)"
                            >
                                {{
                                    activeTabCustomized
                                        ? t('Use shared copy', 'Usar texto compartido')
                                        : t('Customize copy', 'Personalizar texto')
                                }}
                            </Button>
                        </div>

                        <Textarea
                            v-model="activeCopyText"
                            rows="7"
                            :readonly="!editable"
                            :aria-label="
                                activeCopyTab === 'shared'
                                    ? t('Post text', 'Texto')
                                    : t(
                                          `${channelDisplayName(activeCopyTab)} post text`,
                                          `Texto para ${channelDisplayName(activeCopyTab)}`,
                                      )
                            "
                            :aria-invalid="activeTextStatus.over || undefined"
                            aria-describedby="post-text-count"
                            class="min-h-40"
                            :placeholder="t('What would you like to share?', '¿Qué quieres compartir?')"
                        />
                        <div
                            id="post-text-count"
                            aria-live="polite"
                            class="flex flex-wrap items-center justify-between gap-2 text-xs text-muted-foreground"
                        >
                            <div class="flex flex-wrap items-center gap-2">
                                <span
                                    v-for="evaluation in channelEvaluations"
                                    :key="evaluation.network"
                                    :class="
                                        cn(
                                            'tabular-nums',
                                            evaluation.status.over && 'font-medium text-brand-destructive-text',
                                        )
                                    "
                                >
                                    <template v-if="channelEvaluations.length > 1"
                                        >{{ channelDisplayName(evaluation.network) }}: </template
                                    >{{ evaluation.status.count }} /
                                    {{ evaluation.status.max }}
                                </span>
                            </div>
                            <span v-if="overLimitEvaluations.length" class="font-medium text-brand-destructive-text">
                                {{
                                    overLimitEvaluations
                                        .map((item) => {
                                            const over = item.status.count - item.status.max;
                                            return t(
                                                `${over} ${over === 1 ? 'character' : 'characters'} over the ${channelDisplayName(item.network)} limit`,
                                                `${over} ${over === 1 ? 'carácter' : 'caracteres'} por encima del límite de ${channelDisplayName(item.network)}`,
                                            );
                                        })
                                        .join(' · ')
                                }}
                            </span>
                        </div>
                        <template v-if="editable">
                            <label v-if="canSend" class="grid min-w-0 gap-2 text-sm"
                                >{{ t('Schedule for', 'Programar para')
                                }}<Input v-model="local" type="datetime-local" class="min-w-0"
                            /></label>
                            <div
                                v-if="mediaId"
                                class="flex items-center justify-between gap-2 rounded-md border px-3 py-2 text-sm"
                            >
                                <span class="text-muted-foreground">
                                    {{
                                        t(
                                            '1 image attached (shared across selected channels)',
                                            '1 imagen adjunta (compartida entre los canales seleccionados)',
                                        )
                                    }}
                                </span>
                                <Button type="button" size="sm" variant="outline" @click="mediaId = undefined">
                                    <X class="size-4" />{{ t('Remove image', 'Quitar imagen') }}
                                </Button>
                            </div>
                            <MediaLibrary
                                :path="mediaBase"
                                :refresh="mediaRefresh"
                                :invalidate="invalidateMedia"
                                :csrf="csrfToken"
                                picker
                                :selected="mediaId"
                                @choose="mediaId = $event"
                            />
                        </template>
                    </div>
                    <div
                        :class="
                            cn(
                                'grid content-start gap-6 bg-muted/30 p-4 lg:border-l',
                                composerPanel !== 'preview' && 'hidden lg:grid',
                            )
                        "
                    >
                        <PublishingPostPreview
                            v-for="evaluation in channelEvaluations"
                            :key="evaluation.network"
                            :network="evaluation.network"
                            :body="evaluation.body"
                            :image-src="mediaId ? mediaBase + '/' + mediaId : undefined"
                            :when="previewWhen"
                        />
                        <p v-if="!channelEvaluations.length" class="text-sm text-muted-foreground">
                            {{
                                t(
                                    'Select a channel to see its preview.',
                                    'Selecciona un canal para ver su vista previa.',
                                )
                            }}
                        </p>
                    </div>
                </div>
                <footer class="grid gap-3 border-t p-4">
                    <p v-if="selected?.error" role="status" class="text-sm">{{ errorText(selected.error) }}</p>
                    <p v-if="error" role="alert" class="text-sm font-medium text-brand-destructive-text">{{ error }}</p>
                    <template v-if="editable">
                        <p v-if="!canSend" class="text-sm text-muted-foreground">
                            {{
                                t(
                                    `Only ${selected?.author} can send this post, through their own connection.`,
                                    `Solo ${selected?.author} puede enviar esta publicación, con su propia conexión.`,
                                )
                            }}
                        </p>
                        <p v-else-if="disconnectedSelected.length" class="text-sm">
                            {{
                                t(
                                    `Connect ${disconnectedSelected.map(channelDisplayName).join(' & ')} to publish, queue, or schedule. You can still save as an idea or draft.`,
                                    `Conecta ${disconnectedSelected.map(channelDisplayName).join(' y ')} para publicar, encolar o programar. Aún puedes guardar como idea o borrador.`,
                                )
                            }}
                        </p>
                        <p
                            v-else-if="allSelectedQueueable && composerNextSlots.length"
                            class="text-sm text-muted-foreground"
                        >
                            {{
                                t(
                                    'Add to queue uses the next free slot: ',
                                    'Añadir a la cola usa el próximo hueco libre: ',
                                )
                            }}{{
                                composerNextSlots
                                    .map(
                                        (item) =>
                                            `${channelDisplayName(item.network)} ${wallTime(item.slot!, zone).replace('T', ' ')}`,
                                    )
                                    .join(' · ')
                            }}
                        </p>
                        <p
                            v-else-if="
                                composerNextSlots.some((item) => item.slot === undefined && item.scheduleEnabled)
                            "
                            role="status"
                            class="text-sm"
                        >
                            {{
                                t(
                                    'No free posting slot in the next 14 days for one or more selected channels. Schedule an exact time instead.',
                                    'No hay huecos libres en los próximos 14 días para uno o más canales seleccionados. Programa una hora exacta.',
                                )
                            }}
                        </p>
                        <p v-else-if="composerChannels.length" role="status" class="text-sm">
                            {{
                                t(
                                    'Add to queue needs posting times for every selected channel. Set them in Preferences.',
                                    'Añadir a la cola necesita horarios en cada canal seleccionado. Configúralos en Preferencias.',
                                )
                            }}
                        </p>
                        <div class="flex flex-wrap gap-2">
                            <Button
                                v-if="!selected || selected.state === 'draft'"
                                variant="outline"
                                :disabled="busy || unsendable"
                                @click="submit('idea')"
                                >{{ t('Save idea', 'Guardar idea') }}</Button
                            >
                            <Button variant="outline" :disabled="busy || unsendable" @click="submit('save')">{{
                                t('Save draft', 'Guardar borrador')
                            }}</Button>
                            <Button
                                v-if="canSend"
                                variant="outline"
                                :disabled="busy || unsendable || !allSelectedQueueable"
                                @click="submit('queue')"
                                >{{
                                    anySelectedWiremock
                                        ? t('Queue WireMock test', 'Encolar prueba WireMock')
                                        : t('Add to queue', 'Añadir a la cola')
                                }}</Button
                            >
                            <Button
                                v-if="canSend"
                                variant="outline"
                                :disabled="busy || !allSelectedConnected || unsendable"
                                @click="publishNow"
                                >{{
                                    anySelectedWiremock
                                        ? t('Run WireMock test', 'Ejecutar prueba WireMock')
                                        : t('Publish now', 'Publicar ahora')
                                }}</Button
                            >
                            <Button
                                v-if="canSend"
                                :disabled="busy || !allSelectedConnected || !local || unsendable"
                                @click="submit('schedule')"
                                >{{ t('Schedule', 'Programar') }}</Button
                            >
                        </div>
                    </template>
                    <div class="flex flex-wrap gap-2 empty:hidden">
                        <Button
                            v-if="selected?.can_cancel && ['scheduled', 'queued'].includes(selected.state)"
                            variant="ghost"
                            :disabled="busy"
                            @click="submit('cancel')"
                            >{{ t('Cancel delivery', 'Cancelar envío') }}</Button
                        >
                        <Button
                            v-if="selected?.can_delete && ['draft', 'cancelled'].includes(selected.state)"
                            variant="ghost"
                            :disabled="busy"
                            @click="submit('delete')"
                            >{{
                                selected?.idea
                                    ? t('Delete idea', 'Eliminar idea')
                                    : t('Delete draft', 'Eliminar borrador')
                            }}</Button
                        >
                    </div>
                </footer>
            </DialogContent></Dialog
        >
        <AlertDialog v-model:open="confirmPublish">
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>{{
                        t(`Publish on ${composerChannelNames} now?`, `¿Publicar ahora en ${composerChannelNames}?`)
                    }}</AlertDialogTitle>
                    <AlertDialogDescription>{{
                        t(
                            'This creates a public post on your profile. It cannot be recalled from here once it is sent.',
                            'Esto crea una publicación pública en tu perfil. Una vez enviada no se puede retirar desde aquí.',
                        )
                    }}</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>{{ t('Keep editing', 'Seguir editando') }}</AlertDialogCancel>
                    <AlertDialogAction @click="submit('publish')">{{
                        t('Publish now', 'Publicar ahora')
                    }}</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    </WorkspaceShell>
</template>
