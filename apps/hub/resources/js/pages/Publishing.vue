<script lang="ts" setup>
import ActionAlert from '@/components/ActionAlert.vue';
import ActionEmptyState, { type EmptyStateAction } from '@/components/ActionEmptyState.vue';
import ComposerChannelPicker from '@/components/publishing/ComposerChannelPicker.vue';
import ComposerMedia from '@/components/publishing/ComposerMedia.vue';
import MediaLibrary from '@/components/publishing/MediaLibrary.vue';
import AccountSharing from '@/components/publishing/AccountSharing.vue';
import PublishingPreferences from '@/components/publishing/PublishingPreferences.vue';
import PublishingPostPreview from '@/components/publishing/PublishingPostPreview.vue';
import PublishingQueue from '@/components/publishing/PublishingQueue.vue';
import PublishingTimeline from '@/components/publishing/PublishingTimeline.vue';
import PublishingWeekCalendar from '@/components/publishing/PublishingWeekCalendar.vue';
import WorkspaceSharing from '@/components/publishing/WorkspaceSharing.vue';
import type { TransferOverview } from '@/lib/publishing-transfers';
import type { ChannelAccount, ShareRequest } from '@/lib/publishing-account-shares';
import { CalendarDate } from '@internationalized/date';
import { Link, router, usePage } from '@inertiajs/vue3';
import {
    CalendarDays,
    ChevronDown,
    ChevronLeft,
    ChevronRight,
    ImagePlus,
    Link2,
    LayoutList,
    ListPlus,
    Plus,
    Send,
    Trash2,
} from '@lucide/vue';
import { computed, onMounted, onUnmounted, ref, shallowRef, watch } from 'vue';
import { Button } from '@/components/ui/button';
import { ButtonGroup } from '@/components/ui/button-group';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Spinner } from '@/components/ui/spinner';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import DateTimePicker from '@/components/DateTimePicker.vue';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { Textarea } from '@/components/ui/textarea';
import { Pagination, PaginationContent, PaginationNext, PaginationPrevious } from '@/components/ui/pagination';
import { Alert, AlertDescription } from '@/components/ui/alert';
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
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Table, TableBody, TableCaption, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { post, RequestError } from '@/lib/workspace-requests';
import { formatRequestError, type RequestErrorRecovery } from '@/lib/request-errors';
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
    media_ids: string[];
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
    /** Whether the server can search Unsplash. */
    unsplash?: boolean;
}>();
const page = usePage();
const base = computed(() => '/w/' + props.activeWorkspace.id + '/publishing/');
const mediaBase = computed(() => '/w/' + props.activeWorkspace.id + '/media');
const mediaIds = ref<string[]>([]);
const composerMedia = ref<InstanceType<typeof ComposerMedia>>();
const droppingFiles = ref(false);
const mediaRefresh = ref(0);
// An in-flight media mutation can complete after the composer unmounts. Only invalidate
// the current workspace, while keeping picker selection local to the originating component.
/** Files dragged from the desktop; images reordered inside the post are not uploads. */
function carriesFiles(event: DragEvent) {
    return Array.from(event.dataTransfer?.types ?? []).includes('Files');
}

function dragFiles(event: DragEvent, entering: boolean) {
    if (!editable.value || !carriesFiles(event)) return;
    event.preventDefault();
    droppingFiles.value = entering;
}

function leaveDrop(event: DragEvent) {
    const card = event.currentTarget as HTMLElement;
    if (!card.contains(event.relatedTarget as Node | null)) droppingFiles.value = false;
}

function dropFiles(event: DragEvent) {
    if (!editable.value || !carriesFiles(event)) return;
    event.preventDefault();
    droppingFiles.value = false;
    void composerMedia.value?.upload(Array.from(event.dataTransfer?.files ?? []));
}

function pasteImages(event: ClipboardEvent) {
    const files = Array.from(event.clipboardData?.files ?? []);
    if (!editable.value || !files.length) return;
    event.preventDefault();
    void composerMedia.value?.upload(files);
}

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
const calendarModeIcons = { list: LayoutList, week: CalendarDays, month: CalendarDays } as const;
type ActionErrorState = {
    message: string;
    recovery: RequestErrorRecovery;
    action?: string;
};
const busy = ref(false),
    open = ref(false),
    error = ref<ActionErrorState | null>(null),
    body = ref(''),
    local = ref('');
const errorActionLabel = computed(() => {
    if (!error.value) return undefined;
    if (error.value.recovery === 'refresh') return t('Refresh', 'Actualizar');
    if (error.value.recovery === 'retry' && error.value.action) return t('Try again', 'Intentar de nuevo');
    return undefined;
});
function recoverFromError() {
    if (!error.value) return;
    const { recovery, action } = error.value;
    error.value = null;
    if (recovery === 'refresh') {
        refresh();
    } else if (recovery === 'retry' && action) {
        void submit(action);
    }
}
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
            'Test mode accepted this post; no public post was created.',
            'El modo de prueba aceptó esta publicación; no se creó una publicación pública.',
        );
    }
    const targets = composerChannels.value.map((net) => props.channels[net].deliveryTarget);
    if (targets.some((target) => target === null)) {
        return t('Provider configuration is incomplete.', 'La configuración del proveedor está incompleta.');
    }
    if (targets.length > 0 && targets.every((target) => target === 'wiremock')) {
        return t(
            'Test mode only; no public post will be created.',
            'Solo modo de prueba; no se creará una publicación pública.',
        );
    }
    if (targets.length > 0 && targets.every((target) => target === 'simulated')) {
        return t('Simulation only', 'Solo simulación');
    }
    return t('Public post on ', 'Publicación pública en ') + (composerChannelNames.value || networkName.value);
});
/** A post goes only through a connected profile; drafts-only channels have nothing to connect. */
const selectableChannels = computed(() =>
    ALL_CHANNELS.filter(
        (network) => props.channels[network].connected || props.channels[network].driver === 'disabled',
    ),
);
const connectableChannels = computed(() =>
    ALL_CHANNELS.filter((network) => !selectableChannels.value.includes(network)),
);
/** Without a connected profile there is nowhere to send a new post. */
const nothingToPostTo = computed(() => !selected.value && selectableChannels.value.length === 0);
function toggleChannel(network: PublishingChannelKey) {
    const isChecked = !selectedChannels.value.includes(network);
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
type ScheduleMode = 'now' | 'next' | 'custom';
const scheduleMode = ref<ScheduleMode>('custom');
const confirmPublish = ref(false);
const previewWhen = computed(() => (local.value ? `${local.value.replace('T', ' ')} · ${zone.value}` : undefined));
let requestKey = '';
const zone = ref(Intl.DateTimeFormat().resolvedOptions().timeZone);
const zones = [...new Set([zone.value, 'UTC', ...Intl.supportedValuesOf('timeZone')])];
const view = ref(publishingViewFromUrl(page.url));
const showCalendarModes = computed(() => calendarModes.some((mode) => mode === view.value));
const authorName = computed(() =>
    selected.value && !selected.value.mine ? selected.value.author : String(page.props.accountName ?? ''),
);
/** The composer can send only an editable post of the reader's own, through connected profiles. */
const canDeliver = computed(() => editable.value && canSend.value && allSelectedConnected.value);
/** Images every selected channel accepts. */
const maxMedia = computed(() =>
    Math.min(...composerChannels.value.map((network) => props.channels[network].capabilities.maxMedia ?? 1), 20),
);
const primaryLabel = computed(() => {
    const wiremock = anySelectedWiremock.value;
    if (scheduleMode.value === 'now')
        return wiremock ? t('Run test post', 'Ejecutar publicación de prueba') : t('Publish now', 'Publicar ahora');
    if (scheduleMode.value === 'next')
        return wiremock ? t('Queue test post', 'Encolar publicación de prueba') : t('Add to queue', 'Añadir a la cola');
    return t('Schedule', 'Programar');
});
const scheduleModes = computed(() => [
    { value: 'now' as const, label: t('Publish now', 'Publicar ahora'), icon: Send },
    { value: 'next' as const, label: t('Next free slot', 'Próximo hueco libre'), icon: ListPlus },
    { value: 'custom' as const, label: t('Pick a date', 'Elegir fecha'), icon: CalendarDays },
]);
const scheduleModeItem = computed(
    () => scheduleModes.value.find((mode) => mode.value === scheduleMode.value) ?? scheduleModes.value[2],
);
const primaryDisabled = computed(
    () =>
        busy.value ||
        unsendable.value ||
        (scheduleMode.value === 'next' && !allSelectedQueueable.value) ||
        (scheduleMode.value === 'custom' && !local.value),
);
const scheduleHelp = computed(() => {
    if (scheduleMode.value === 'now')
        return t(
            `Sends to ${composerChannelNames.value} right away.`,
            `Se envía a ${composerChannelNames.value} al momento.`,
        );
    if (allSelectedQueueable.value)
        return (
            t('Next free slot: ', 'Próximo hueco libre: ') +
            composerNextSlots.value
                .map((item) => {
                    const when = wallTime(item.slot!, zone.value).replace('T', ' ');
                    return composerNextSlots.value.length > 1 ? `${channelDisplayName(item.network)} ${when}` : when;
                })
                .join(' · ')
        );
    if (composerNextSlots.value.some((item) => item.slot === undefined && item.scheduleEnabled))
        return t(
            'No free posting slot in the next 14 days. Pick a date instead.',
            'No hay huecos libres en los próximos 14 días. Elige una fecha.',
        );
    return t(
        'The queue needs posting times for every selected channel. Set them in Preferences.',
        'La cola necesita horarios en cada canal seleccionado. Configúralos en Preferencias.',
    );
});

function overLimit(network: PublishingChannelKey, over: number) {
    return t(
        `${over} ${over === 1 ? 'character' : 'characters'} over the ${channelDisplayName(network)} limit`,
        `${over} ${over === 1 ? 'carácter' : 'caracteres'} por encima del límite de ${channelDisplayName(network)}`,
    );
}

function runPrimary() {
    if (scheduleMode.value === 'now') publishNow();
    else void submit(scheduleMode.value === 'next' ? 'queue' : 'schedule');
}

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
    return cn(
        'inline-flex h-10 items-center gap-2 border-b-2 px-1 text-sm font-medium whitespace-nowrap transition-colors focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none',
        view.value === tab
            ? 'border-foreground text-foreground'
            : 'border-transparent text-muted-foreground hover:text-foreground',
    );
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
const pageTitle = computed(() => {
    switch (view.value) {
        case 'ideas':
            return 'Ideas';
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
const emptyListActions = computed<EmptyStateAction[]>(() => {
    if (view.value === 'attention') return [];
    const primaryLabel =
        view.value === 'ideas'
            ? t('Save an idea', 'Guardar una idea')
            : view.value === 'drafts'
              ? t('Create a draft', 'Crear un borrador')
              : t('Create a post', 'Crear una publicación');
    const actions: EmptyStateAction[] = [{ label: primaryLabel, onClick: () => editor() }];
    if (!props.connected && props.driver !== 'disabled') {
        actions.push({
            label:
                props.driver === 'simulated'
                    ? t('Set up simulator', 'Configurar simulador')
                    : t('Connect a profile', 'Conectar un perfil'),
            onClick: () => void submit('connect'),
            disabled: busy.value,
        });
    }
    return actions;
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
    return `${formatCalendarDate(first, { month: 'short', day: 'numeric' })} – ${formatCalendarDate(last, {
        month: 'short',
        day: 'numeric',
        year: 'numeric',
    })}`;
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
    if (!value) {
        editor();
        return;
    }
    editor(undefined, value.slice(0, 10));
    local.value = value;
}

/** A day that has gone by takes no new post, as the week view's past hours do. */
function isPastDay(day: CalendarDate) {
    return day.toString() < today();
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
        mocked: ['Test mode', 'Modo de prueba'],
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

function editor(entry?: Entry, day?: string, hour?: number, minute = 0) {
    selected.value = entry;
    mediaIds.value = [...(entry?.media_ids ?? [])];
    requestKey = crypto.randomUUID();
    error.value = null;
    composerPanel.value = 'edit';
    activeCopyTab.value = 'shared';
    channelOverrides.value = {};
    selectedChannels.value = entry
        ? [entry.network]
        : selectableChannels.value.filter((network) => props.network === 'all' || network === props.network);
    body.value = entry?.body ?? '';
    local.value = entry?.due_at
        ? wallTime(entry.due_at, zone.value)
        : day
          ? `${day}T${String(hour ?? 9).padStart(2, '0')}:${String(minute).padStart(2, '0')}`
          : '';
    scheduleMode.value = entry?.due_at || day || !allSelectedQueueable.value ? 'custom' : 'next';
    open.value = true;
}

function publishNow() {
    if (anyChannelConfirmsPublish(composerChannels.value, props.channels)) confirmPublish.value = true;
    else void submit('publish');
}

let connectTarget: PublishingChannelKey | undefined;
function connect(network: PublishingChannelKey) {
    if (busy.value) return;
    connectTarget = network;
    void submit('connect');
}

function createFromSlot(day: string, hour: number, minute: number) {
    editor(undefined, day, hour, minute);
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
    error.value = null;
    if (action === 'schedule' && (!due || due * 1000 <= Date.now())) {
        error.value = {
            message: t('Choose an unambiguous future time.', 'Elige una hora futura sin ambigüedad.'),
            recovery: 'none',
        };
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
            const targetNetwork = connectTarget ?? (props.network === 'threads' ? 'threads' : 'linkedin');
            connectTarget = undefined;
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
            const data: Record<string, string | number | string[] | null> = {
                action,
                body: body.value,
                zone: zone.value,
                request_key: requestKey,
                driver: channelMeta.driver,
                id: selected.value.id,
                revision: selected.value.revision,
                media_ids: mediaIds.value,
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
                    media_ids: mediaIds.value,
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
        if (batchDetail) {
            error.value = { message: batchDetail, recovery: 'none' };
        } else {
            const mapped = formatRequestError(reason, t, {
                uncertainDelivery: ['publish', 'queue', 'schedule'].includes(action),
                overrides: {
                    403: {
                        message: [
                            'Only its author can send this post, and only its author or an owner can cancel or delete it.',
                            'Solo su autor puede enviar esta publicación, y solo su autor o un propietario pueden cancelarla o eliminarla.',
                        ],
                        recovery: 'none',
                    },
                },
            });
            error.value = { ...mapped, action };
        }
    } finally {
        busy.value = false;
    }
}
</script>
<template>
    <WorkspaceShell :title="pageTitle">
        <template #toolbar>
            <Button size="sm" @click="editor()">
                <Plus />
                {{ t('New post', 'Nueva publicación') }}
            </Button>
        </template>
        <section class="flex flex-wrap items-start justify-between gap-4">
            <div class="min-w-0">
                <h1 class="text-2xl font-semibold tracking-tight">
                    {{ pageTitle }}
                </h1>
                <p class="mt-1 flex items-center gap-2 text-sm text-muted-foreground">
                    <span>{{ activeWorkspace.name }}</span>
                    <span aria-hidden="true">·</span>
                    <span
                        :class="cn('size-1.5 rounded-full bg-muted-foreground/50', connected && 'bg-chart-2')"
                        aria-hidden="true"
                    />
                    <span>{{
                        driver === 'simulated'
                            ? t('Simulation · nothing is sent', 'Simulación · sin envíos reales')
                            : driver === 'disabled'
                              ? t('Drafts only', 'Solo borradores')
                              : t('Public visibility', 'Visibilidad pública')
                    }}</span>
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
                :disabled="busy"
                variant="outline"
                @click="submit(connected ? 'disconnect' : 'connect')"
                >{{
                    connected
                        ? t('Disconnect', 'Desconectar')
                        : driver === 'simulated'
                          ? t('Connect simulator', 'Conectar simulador')
                          : t('Connect ', 'Conectar ') + networkName
                }}
            </Button>
        </section>
        <ActionAlert
            v-if="error && !open"
            :message="error.message"
            :action-label="errorActionLabel"
            :action-disabled="busy"
            @action="recoverFromError"
        />
        <div
            v-if="view !== 'media' && view !== 'preferences'"
            class="flex flex-wrap items-end justify-between gap-x-4 gap-y-3 border-b"
        >
            <nav
                v-if="showListTabs"
                :aria-label="t('Post lists', 'Listas de publicaciones')"
                class="-mx-1 -mb-px max-w-full overflow-x-auto overflow-y-hidden px-1 [scrollbar-width:none]"
            >
                <div class="flex w-max gap-5">
                    <Link
                        v-for="tab in listTabs"
                        :key="tab.view"
                        :aria-current="view === tab.view ? 'page' : undefined"
                        :class="listTabClass(tab.view)"
                        :href="`/w/${activeWorkspace.id}/publishing?view=${tab.view}&network=${network}`"
                        preserve-scroll
                        preserve-state
                        >{{ listTabLabel(tab.view) }}
                        <Badge class="h-5 min-w-5 px-1.5 tabular-nums" variant="secondary">{{ tab.count }}</Badge></Link
                    >
                </div>
            </nav>
            <div v-else-if="view === 'week' || view === 'month'" class="flex min-w-0 flex-wrap items-center gap-1 pb-3">
                <Button :aria-label="t('Previous', 'Anterior')" size="icon-sm" variant="ghost" @click="move(-1)">
                    <ChevronLeft />
                </Button>
                <Button :aria-label="t('Next', 'Siguiente')" size="icon-sm" variant="ghost" @click="move(1)">
                    <ChevronRight />
                </Button>
                <span
                    aria-live="polite"
                    class="min-w-0 px-1 text-base font-semibold sm:px-2"
                    data-testid="calendar-period"
                >
                    {{ periodLabel }}
                </span>
                <Button size="sm" variant="outline" @click="goToday">{{ t('Today', 'Hoy') }}</Button>
            </div>
            <div class="flex flex-wrap items-center gap-2 pb-3 sm:ml-auto sm:justify-end">
                <fieldset
                    :aria-label="t('Channel filter', 'Filtro de canales')"
                    class="inline-flex rounded-lg border bg-background p-0.5"
                >
                    <Button
                        v-for="option in networkFilterOptions"
                        :key="option.value"
                        :aria-pressed="network === option.value"
                        :class="cn('text-muted-foreground', network === option.value && 'bg-muted text-foreground')"
                        size="sm"
                        variant="ghost"
                        @click="setNetwork(option.value)"
                        >{{ option.label() }}
                    </Button>
                </fieldset>
                <fieldset
                    v-if="showCalendarModes"
                    :aria-label="t('Calendar view', 'Vista del calendario')"
                    class="inline-flex rounded-lg border bg-background p-0.5"
                >
                    <Button
                        v-for="mode in calendarModes"
                        :key="mode"
                        :aria-pressed="view === mode"
                        :class="cn('text-muted-foreground', view === mode && 'bg-muted text-foreground')"
                        size="sm"
                        variant="ghost"
                        @click="setView(mode)"
                        ><component :is="calendarModeIcons[mode]" data-icon="inline-start" />{{ label(mode) }}
                    </Button>
                </fieldset>
                <NativeSelect v-model="zone" :aria-label="t('Time zone', 'Zona horaria')" class="max-w-56" size="sm">
                    <NativeSelectOption v-for="item in zones" :key="item" :value="item">{{ item }}</NativeSelectOption>
                </NativeSelect>
            </div>
        </div>
        <MediaLibrary
            v-if="view === 'media'"
            :csrf="csrfToken"
            :invalidate="invalidateMedia"
            :path="mediaBase"
            :refresh="mediaRefresh"
        />
        <div v-else-if="view === 'preferences'" class="grid gap-8">
            <PublishingPreferences
                :schedule="schedule"
                :workspace-id="activeWorkspace.id"
                :network="network === 'threads' ? 'threads' : 'linkedin'"
            />
            <AccountSharing
                :accounts="accounts"
                :csrf="csrfToken"
                :owner="activeWorkspace.role === 'owner'"
                :requests="accountShares"
                :workspace-id="activeWorkspace.id"
            />
            <WorkspaceSharing
                :csrf="csrfToken"
                :owner="activeWorkspace.role === 'owner'"
                :transfers="transfers"
                :workspace-id="activeWorkspace.id"
            />
        </div>
        <section v-else-if="view === 'insights'" class="grid gap-4">
            <article>
                <Card>
                    <CardHeader>
                        <CardTitle as="h2">{{ t('Publishing activity', 'Actividad de publicación') }}</CardTitle>
                        <CardDescription
                            >{{ t('Historical totals for ', 'Totales históricos para ') + networkName }}
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        <Empty v-if="!hasLocalMetrics">
                            <EmptyHeader>
                                <EmptyTitle as="h3"
                                    >{{ t('No publishing data yet', 'Todavía no hay datos de publicación') }}
                                </EmptyTitle>
                                <EmptyDescription
                                    >{{
                                        t(
                                            'Metrics appear when this channel has posts.',
                                            'Las métricas aparecerán cuando este canal tenga publicaciones.',
                                        )
                                    }}
                                </EmptyDescription>
                            </EmptyHeader>
                        </Empty>
                        <dl v-else class="grid gap-4 sm:grid-cols-3">
                            <div v-for="metric in insightsMetrics" :key="metric.label" class="rounded-md border p-3">
                                <dt class="text-sm text-muted-foreground">{{ metric.label }}</dt>
                                <dd class="mt-1 text-2xl font-semibold tabular-nums">{{ metric.value }}</dd>
                            </div>
                        </dl>
                    </CardContent>
                </Card>
            </article>
        </section>
        <section v-else-if="view === 'reports'" class="grid gap-4">
            <article>
                <Card>
                    <CardHeader>
                        <CardTitle as="h2">{{ t('Post outcomes', 'Resultados de publicaciones') }}</CardTitle>
                        <CardDescription
                            >{{
                                t(
                                    'Counts from this workspace and channel only.',
                                    'Conteos de este espacio y canal únicamente.',
                                )
                            }}
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        <Empty v-if="!hasLocalMetrics">
                            <EmptyHeader>
                                <EmptyTitle as="h3"
                                    >{{ t('No report data yet', 'Todavía no hay datos para informes') }}
                                </EmptyTitle>
                                <EmptyDescription
                                    >{{
                                        t(
                                            'Post outcomes will appear when this channel has activity.',
                                            'Los resultados aparecerán cuando este canal tenga actividad.',
                                        )
                                    }}
                                </EmptyDescription>
                            </EmptyHeader>
                        </Empty>
                        <Table v-else>
                            <TableCaption>
                                {{ t('Post outcome counts for ', 'Conteos de resultados para ') + networkName }}
                            </TableCaption>
                            <TableHeader>
                                <TableRow>
                                    <TableHead scope="col">{{ t('State', 'Estado') }}</TableHead>
                                    <TableHead class="text-right" scope="col"
                                        >{{ t('Posts', 'Publicaciones') }}
                                    </TableHead>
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
            <div :aria-busy="calendarLoading" class="min-w-0">
                <output v-if="calendarLoading" class="block mb-2 text-sm text-muted-foreground">
                    {{ t('Loading this period…', 'Cargando este período…') }}
                </output>
                <output v-else-if="!hasVisibleCalendarEntries" class="block mb-2 text-sm text-muted-foreground">
                    {{ t('No scheduled posts in this period.', 'No hay publicaciones programadas en este período.') }}
                </output>
                <ul
                    v-if="view === 'week' && partialDays.length"
                    :aria-label="t('Days not fully listed', 'Días no listados del todo')"
                    class="mb-2 grid gap-1 text-sm text-muted-foreground"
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
                        <Button class="h-auto p-0" size="sm" variant="link" @click="setView('list')"
                            >{{
                                t(
                                    'Open All posts to see every post, page by page',
                                    'Abrir Todas para ver cada publicación, página a página',
                                )
                            }}
                        </Button>
                    </li>
                </ul>
                <PublishingWeekCalendar
                    v-if="view === 'week'"
                    :dates="dates"
                    :entries="entries"
                    :network-name="networkName"
                    :state-label="label"
                    :zone="zone"
                    @create="createFromSlot"
                    @edit="editEntry"
                />
                <template v-else>
                    <div aria-hidden="true" class="mb-1 grid grid-cols-7 gap-px">
                        <div
                            v-for="weekday in weekdays"
                            :key="weekday"
                            class="min-w-0 p-1 text-center text-xs text-muted-foreground"
                        >
                            {{ weekday }}
                        </div>
                    </div>
                    <div
                        :aria-label="t('Monthly publishing calendar', 'Calendario mensual de publicaciones')"
                        class="grid grid-cols-7 gap-px overflow-hidden rounded-lg border bg-border"
                        role="region"
                    >
                        <div
                            v-for="day in dates"
                            :key="day.toString()"
                            :class="
                                cn(
                                    !isInCurrentMonth(day) && 'bg-muted/40',
                                    isPastDay(day) && 'past-day text-muted-foreground',
                                )
                            "
                            class="group/day relative flex min-h-20 min-w-0 flex-col gap-1 bg-background p-1 sm:min-h-28 sm:p-2"
                        >
                            <Button
                                :aria-current="isToday(day) ? 'date' : undefined"
                                :class="
                                    cn(
                                        isToday(day) &&
                                            'bg-primary font-semibold text-primary-foreground hover:bg-primary/90 hover:text-primary-foreground',
                                        !isToday(day) && isInCurrentMonth(day) && 'text-foreground',
                                        !isToday(day) && !isInCurrentMonth(day) && 'text-muted-foreground',
                                    )
                                "
                                :disabled="isPastDay(day)"
                                class="h-auto w-fit justify-start px-1 text-left font-normal disabled:opacity-100 sm:text-sm"
                                size="xs"
                                variant="ghost"
                                @click="editor(undefined, day.toString())"
                            >
                                {{ formatCalendarDate(day, { weekday: 'short', day: 'numeric' })
                                }}<span class="sr-only">, {{ formatCalendarDate(day, { dateStyle: 'full' }) }}</span>
                            </Button>
                            <button
                                v-for="entry in previewOf(day).shown"
                                :key="entry.id"
                                class="block w-full min-w-0 overflow-hidden rounded-md border bg-card px-1.5 py-1 text-left text-xs text-foreground shadow-xs hover:border-ring/60 focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
                                type="button"
                                @click="editor(entry)"
                            >
                                <span class="sr-only">{{ formatCalendarDate(day, { dateStyle: 'full' }) }}, </span>
                                <span class="flex min-w-0 items-center gap-1 text-muted-foreground tabular-nums">
                                    <span class="truncate"
                                        >{{ wallTime(entry.due_at!, zone).slice(11) }} · {{ label(entry.state) }}</span
                                    >
                                    <span
                                        v-if="network === 'all'"
                                        class="shrink-0 rounded bg-muted px-1 text-[10px] font-medium text-foreground"
                                        >{{ channelDisplayName(entry.network) }}</span
                                    >
                                </span>
                                <span class="block truncate text-foreground">{{ entry.body }}</span>
                            </button>
                            <Button
                                v-if="previewOf(day).more"
                                class="w-fit justify-start px-1 text-muted-foreground"
                                size="xs"
                                variant="ghost"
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
                                v-if="!isPastDay(day)"
                                :aria-label="
                                    t(
                                        `Create post on ${formatCalendarDate(day, { dateStyle: 'full' })}`,
                                        `Crear publicación el ${formatCalendarDate(day, { dateStyle: 'full' })}`,
                                    )
                                "
                                class="mt-auto ml-auto opacity-0 transition-opacity group-hover/day:opacity-100 focus-visible:opacity-100 max-sm:hidden"
                                size="xs"
                                variant="outline"
                                @click="editor(undefined, day.toString())"
                            >
                                <Plus data-icon="inline-start" />
                                {{ t('New', 'Nueva') }}
                            </Button>
                            <Button
                                :aria-label="
                                    t('Create draft for ', 'Crear borrador para ') +
                                    formatCalendarDate(day, { dateStyle: 'full' })
                                "
                                class="mt-auto self-start text-muted-foreground"
                                size="icon-xs"
                                variant="ghost"
                                @click="editor(undefined, day.toString())"
                            >
                                <Plus />
                            </Button>
                        </div>
                    </div>
                </template>
            </div>
            <aside
                :aria-label="t('Drafts without a date', 'Borradores sin fecha')"
                class="grid content-start gap-2 rounded-xl border bg-muted/30 p-3"
            >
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
                    <Button class="h-auto p-0 text-xs" size="sm" variant="link" @click="setView('drafts')"
                        >{{ t('Open Drafts', 'Abrir Borradores') }}
                    </Button>
                </p>
                <ul v-if="undated.length" class="grid max-h-[28rem] gap-1 overflow-y-auto">
                    <li v-for="entry in undated" :key="entry.id">
                        <button
                            :aria-label="t('Open draft: ', 'Abrir borrador: ') + entry.body"
                            class="w-full rounded-lg border bg-card px-3 py-2 text-left text-sm shadow-xs transition-colors hover:border-ring/60 focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
                            type="button"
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
            :error-label="errorText"
            :held="network === 'all' ? [] : heldSlots"
            :media-base="mediaBase"
            :preferences-href="`/w/${activeWorkspace.id}/publishing?view=preferences&network=${network === 'threads' ? 'threads' : 'linkedin'}`"
            :schedule-enabled="network === 'all' ? true : schedule.enabled && schedule.slots.length > 0"
            :slots="prevCursor || network === 'all' ? [] : upcomingSlots"
            :state-label="label"
            :zone="zone"
            @create="createAtLocalTime"
            @edit="editEntry"
        />
        <div v-else class="flex min-w-0 flex-col gap-4">
            <Alert v-if="view === 'attention' && entries.length" class="mx-auto max-w-3xl">
                <AlertDescription>{{
                    t(
                        'A failed post can be edited and scheduled again. When the result is unknown, check the network first: the Hub never sends it again on its own.',
                        'Una publicación fallida se puede editar y volver a programar. Si el resultado es desconocido, revisa primero la red: el Hub nunca la vuelve a enviar por su cuenta.',
                    )
                }}</AlertDescription>
            </Alert>
            <PublishingTimeline
                v-if="entries.length"
                :entries="entries"
                :error-label="errorText"
                :media-base="mediaBase"
                :state-label="label"
                :zone="zone"
                @edit="editEntry"
            />
            <ActionEmptyState
                v-else
                :actions="emptyListActions"
                :description="emptyState[1]"
                :title="emptyState[0]"
                class="mx-auto w-full max-w-3xl rounded-xl border border-dashed"
                title-as="h2"
            />
        </div>
        <nav
            v-if="
                ['list', 'ideas', 'drafts', 'published', 'attention', 'queue'].includes(view) &&
                (prevCursor || nextCursor)
            "
            :aria-label="t('Post pages', 'Páginas de publicaciones')"
            class="flex flex-wrap items-center justify-end gap-2"
        >
            <Pagination
                :disabled="busy || paging"
                :items-per-page="pageSize"
                :page="pagerPage"
                :total="pagerPages * pageSize"
                class="mx-0 w-auto justify-end"
                @update:page="(target: number) => (target > pagerPage ? nextPage() : previousPage())"
            >
                <PaginationContent>
                    <PaginationPrevious size="sm">
                        <ChevronLeft data-icon="inline-start" />
                        {{ t('Previous page', 'Página anterior') }}
                    </PaginationPrevious>
                    <span aria-live="polite" class="px-2 text-sm text-muted-foreground tabular-nums">{{
                        t(
                            `Showing ${posts.length} of ${listTotal} posts`,
                            `Se muestran ${posts.length} de ${listTotal} publicaciones`,
                        )
                    }}</span>
                    <PaginationNext size="sm">
                        {{ t('Next page', 'Página siguiente') }}
                        <ChevronRight data-icon="inline-end" />
                    </PaginationNext>
                </PaginationContent>
            </Pagination>
        </nav>
        <Dialog v-model:open="open">
            <DialogContent
                class="flex max-h-[92dvh] flex-col gap-0 overflow-hidden p-0 sm:max-w-5xl lg:h-[min(92dvh,48rem)]"
            >
                <DialogHeader class="border-b px-5 py-4 pr-12">
                    <DialogTitle
                        >{{
                            selected
                                ? selected.idea
                                    ? t('Edit idea', 'Editar idea')
                                    : t('Edit post', 'Editar publicación') + ' · ' + label(selected.state)
                                : t('Create post', 'Crear publicación')
                        }}
                    </DialogTitle>
                    <DialogDescription>{{ composerDescription }} · {{ zone }}</DialogDescription>
                </DialogHeader>
                <fieldset
                    :aria-label="t('Composer panels', 'Paneles del editor')"
                    class="flex gap-1 border-b px-4 py-2 lg:hidden"
                >
                    <Button
                        v-for="panel in ['edit', 'preview'] as const"
                        :key="panel"
                        :aria-pressed="composerPanel === panel"
                        :class="cn('text-muted-foreground', composerPanel === panel && 'bg-muted text-foreground')"
                        size="sm"
                        variant="ghost"
                        @click="composerPanel = panel"
                        >{{ panel === 'edit' ? t('Edit', 'Editar') : t('Preview', 'Vista previa') }}
                    </Button>
                </fieldset>
                <div class="grid min-h-0 flex-1 overflow-y-auto lg:grid-cols-[minmax(0,1fr)_24rem] lg:overflow-hidden">
                    <div
                        :class="
                            cn(
                                'flex min-w-0 flex-col gap-4 p-5 lg:overflow-y-auto',
                                composerPanel !== 'edit' && 'hidden lg:flex',
                            )
                        "
                    >
                        <Empty v-if="nothingToPostTo" class="flex-1 border">
                            <EmptyHeader>
                                <EmptyTitle as="h3">{{
                                    t('Connect a channel to create posts', 'Conecta un canal para crear publicaciones')
                                }}</EmptyTitle>
                                <EmptyDescription>{{
                                    t(
                                        'Posts are sent through your own connected profiles. Connect LinkedIn or Threads to start writing.',
                                        'Las publicaciones se envían con tus propios perfiles conectados. Conecta LinkedIn o Threads para empezar a escribir.',
                                    )
                                }}</EmptyDescription>
                            </EmptyHeader>
                            <div class="flex flex-wrap justify-center gap-2">
                                <Button
                                    v-for="network in connectableChannels"
                                    :key="network"
                                    :disabled="busy"
                                    variant="outline"
                                    @click="connect(network)"
                                >
                                    <Link2 data-icon="inline-start" />
                                    {{ t('Connect ', 'Conectar ') + channelDisplayName(network) }}
                                </Button>
                            </div>
                        </Empty>
                        <template v-else>
                            <div class="flex flex-col gap-2">
                                <ComposerChannelPicker
                                    :accounts="accounts"
                                    :busy="busy"
                                    :channels="selected ? [selected.network] : selectableChannels"
                                    :connectable="connectableChannels"
                                    :locked="!!selected"
                                    :selected="composerChannels"
                                    @connect="connect"
                                    @toggle="toggleChannel"
                                />
                                <p v-if="!selected && !selectedChannels.length" class="text-xs text-muted-foreground">
                                    {{ t('Select at least one channel.', 'Selecciona al menos un canal.') }}
                                </p>
                            </div>
                            <div
                                v-if="!selected && selectedChannels.length > 1"
                                class="flex flex-wrap items-center justify-between gap-2"
                            >
                                <ToggleGroup
                                    :aria-label="t('Copy per channel', 'Texto por canal')"
                                    :model-value="activeCopyTab"
                                    size="sm"
                                    type="single"
                                    variant="outline"
                                    @update:model-value="(tab) => tab && (activeCopyTab = tab as typeof activeCopyTab)"
                                >
                                    <ToggleGroupItem value="shared">{{ t('Shared', 'Compartido') }}</ToggleGroupItem>
                                    <ToggleGroupItem
                                        v-for="evaluation in channelEvaluations"
                                        :key="evaluation.network"
                                        :value="evaluation.network"
                                    >
                                        {{ channelDisplayName(evaluation.network) }}
                                        <Badge v-if="evaluation.status.over" variant="destructive"
                                            >{{ evaluation.status.count }}/{{ evaluation.status.max }}</Badge
                                        >
                                        <Badge v-else-if="evaluation.customized" variant="secondary">{{
                                            t('Custom', 'Propio')
                                        }}</Badge>
                                    </ToggleGroupItem>
                                </ToggleGroup>
                                <Button
                                    v-if="activeCopyTab !== 'shared'"
                                    size="xs"
                                    type="button"
                                    variant="ghost"
                                    @click="setChannelOverride(activeCopyTab, !activeTabCustomized)"
                                >
                                    {{
                                        activeTabCustomized
                                            ? t('Use shared copy', 'Usar texto compartido')
                                            : t('Customize copy', 'Personalizar texto')
                                    }}
                                </Button>
                            </div>
                            <div
                                :class="
                                    cn(
                                        'relative flex min-h-72 flex-1 flex-col rounded-xl border bg-background shadow-xs transition-[color,box-shadow] focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50',
                                        activeTextStatus.over &&
                                            'border-destructive focus-within:border-destructive focus-within:ring-destructive/20',
                                        droppingFiles && 'border-ring ring-3 ring-ring/50',
                                    )
                                "
                                @dragenter="dragFiles($event, true)"
                                @dragleave="leaveDrop"
                                @dragover="dragFiles($event, true)"
                                @drop="dropFiles"
                            >
                                <div
                                    v-if="droppingFiles"
                                    class="pointer-events-none absolute inset-0 z-10 grid place-items-center rounded-xl bg-background/85 text-sm font-medium"
                                >
                                    <span class="flex flex-col items-center gap-2">
                                        <ImagePlus aria-hidden="true" class="size-6" />
                                        {{ t('Drop images to add them', 'Suelta las imágenes para añadirlas') }}
                                    </span>
                                </div>
                                <Textarea
                                    v-model="activeCopyText"
                                    :aria-invalid="activeTextStatus.over || undefined"
                                    :aria-label="
                                        activeCopyTab === 'shared'
                                            ? t('Post text', 'Texto')
                                            : t(
                                                  `${channelDisplayName(activeCopyTab)} post text`,
                                                  `Texto para ${channelDisplayName(activeCopyTab)}`,
                                              )
                                    "
                                    :placeholder="t('What would you like to share?', '¿Qué quieres compartir?')"
                                    :readonly="!editable"
                                    aria-describedby="post-text-count"
                                    @paste="pasteImages"
                                    class="min-h-48 flex-1 resize-none rounded-none border-0 bg-transparent p-4 shadow-none focus-visible:ring-0 aria-invalid:ring-0 dark:bg-transparent"
                                />
                                <div class="flex flex-wrap items-end gap-3 border-t px-4 py-3">
                                    <ComposerMedia
                                        ref="composerMedia"
                                        v-model="mediaIds"
                                        :csrf="csrfToken"
                                        :editable="editable"
                                        :max="maxMedia"
                                        :path="mediaBase"
                                        :unsplash="unsplash ? `/w/${activeWorkspace.id}/unsplash-photos` : undefined"
                                        class="flex-1"
                                        :invalidate="invalidateMedia"
                                    />
                                    <p
                                        id="post-text-count"
                                        aria-live="polite"
                                        class="ml-auto flex flex-wrap justify-end gap-x-3 text-xs text-muted-foreground tabular-nums"
                                    >
                                        <span
                                            v-for="evaluation in channelEvaluations"
                                            :key="evaluation.network"
                                            :class="cn(evaluation.status.over && 'font-medium text-destructive')"
                                        >
                                            <template v-if="channelEvaluations.length > 1"
                                                >{{ channelDisplayName(evaluation.network) }} </template
                                            >{{ evaluation.status.count }} / {{ evaluation.status.max }}
                                            <template v-if="evaluation.status.over">
                                                ·
                                                {{
                                                    overLimit(
                                                        evaluation.network,
                                                        evaluation.status.count - evaluation.status.max,
                                                    )
                                                }}
                                            </template>
                                        </span>
                                    </p>
                                </div>
                            </div>
                        </template>
                        <Alert v-if="selected?.error" variant="destructive">
                            <AlertDescription>{{ errorText(selected.error) }}</AlertDescription>
                        </Alert>
                    </div>
                    <div
                        :class="
                            cn(
                                'flex min-h-0 min-w-0 flex-col bg-muted/30 lg:border-l',
                                composerPanel !== 'preview' && 'hidden lg:flex',
                            )
                        "
                    >
                        <div class="flex flex-1 flex-col gap-6 p-5 lg:overflow-y-auto">
                            <PublishingPostPreview
                                v-for="evaluation in channelEvaluations"
                                :key="evaluation.network"
                                :author="authorName"
                                :body="evaluation.body"
                                :images="mediaIds.map((id) => mediaBase + '/' + id)"
                                :network="evaluation.network"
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
                </div>
                <footer class="flex flex-col gap-3 border-t px-5 py-3">
                    <template v-if="editable && !nothingToPostTo">
                        <p v-if="!canSend" class="text-sm text-muted-foreground">
                            {{
                                t(
                                    `Only ${selected?.author} can send this post, through their own connection.`,
                                    `Solo ${selected?.author} puede enviar esta publicación, con su propia conexión.`,
                                )
                            }}
                        </p>
                        <p v-else-if="disconnectedSelected.length" class="text-sm text-muted-foreground">
                            {{
                                t(
                                    `Connect ${disconnectedSelected.map(channelDisplayName).join(' & ')} to publish, queue, or schedule. You can still save as an idea or draft.`,
                                    `Conecta ${disconnectedSelected.map(channelDisplayName).join(' y ')} para publicar, encolar o programar. Aún puedes guardar como idea o borrador.`,
                                )
                            }}
                        </p>
                    </template>
                    <ActionAlert
                        v-if="error"
                        :action-disabled="busy"
                        :action-label="errorActionLabel"
                        :message="error.message"
                        @action="recoverFromError"
                    />
                    <div class="flex flex-wrap items-center gap-2">
                        <Button
                            v-if="selected?.can_delete && ['draft', 'cancelled'].includes(selected.state)"
                            :aria-label="
                                selected?.idea
                                    ? t('Delete idea', 'Eliminar idea')
                                    : t('Delete draft', 'Eliminar borrador')
                            "
                            :disabled="busy"
                            size="icon"
                            variant="ghost"
                            class="text-destructive hover:text-destructive"
                            @click="submit('delete')"
                        >
                            <Trash2 />
                        </Button>
                        <Button
                            v-if="selected?.can_cancel && ['scheduled', 'queued'].includes(selected.state)"
                            :disabled="busy"
                            variant="outline"
                            @click="submit('cancel')"
                            >{{ t('Cancel delivery', 'Cancelar envío') }}
                        </Button>
                        <template v-if="editable && !nothingToPostTo">
                            <Button
                                v-if="!selected || selected.state === 'draft'"
                                :disabled="busy || unsendable"
                                class="text-muted-foreground"
                                variant="ghost"
                                @click="submit('idea')"
                                >{{ t('Save idea', 'Guardar idea') }}
                            </Button>
                            <Button
                                :disabled="busy || unsendable"
                                :class="
                                    cn(canDeliver && 'text-muted-foreground', !canDeliver && 'max-sm:flex-1 sm:ml-auto')
                                "
                                :variant="canDeliver ? 'ghost' : 'default'"
                                @click="submit('save')"
                                >{{ t('Save draft', 'Guardar borrador') }}
                            </Button>
                            <div v-if="canDeliver" class="flex flex-wrap items-center gap-2 max-sm:w-full sm:ml-auto">
                                <DateTimePicker
                                    v-if="scheduleMode === 'custom'"
                                    id="post-schedule"
                                    v-model="local"
                                    :label="t('Schedule for', 'Programar para')"
                                />
                                <ButtonGroup class="max-sm:w-full">
                                    <DropdownMenu>
                                        <DropdownMenuTrigger as-child>
                                            <Button
                                                :aria-label="t('When to publish', 'Cuándo publicar')"
                                                variant="outline"
                                            >
                                                <component :is="scheduleModeItem.icon" data-icon="inline-start" />
                                                <span class="max-sm:sr-only">{{ scheduleModeItem.label }}</span>
                                                <ChevronDown data-icon="inline-end" />
                                            </Button>
                                        </DropdownMenuTrigger>
                                        <DropdownMenuContent align="end">
                                            <DropdownMenuRadioGroup
                                                :model-value="scheduleMode"
                                                @update:model-value="(mode) => (scheduleMode = mode as ScheduleMode)"
                                            >
                                                <DropdownMenuRadioItem
                                                    v-for="mode in scheduleModes"
                                                    :key="mode.value"
                                                    :value="mode.value"
                                                >
                                                    <component :is="mode.icon" />
                                                    {{ mode.label }}
                                                </DropdownMenuRadioItem>
                                            </DropdownMenuRadioGroup>
                                        </DropdownMenuContent>
                                    </DropdownMenu>
                                    <Button
                                        :disabled="primaryDisabled"
                                        class="min-w-36 max-sm:flex-1"
                                        @click="runPrimary"
                                    >
                                        <Spinner v-if="busy" data-icon="inline-start" />
                                        {{ primaryLabel }}
                                    </Button>
                                </ButtonGroup>
                            </div>
                        </template>
                    </div>
                    <output
                        v-if="editable && canDeliver && scheduleMode !== 'custom'"
                        class="block text-right text-xs text-muted-foreground"
                    >
                        {{ scheduleHelp }}
                    </output>
                </footer>
            </DialogContent>
        </Dialog>
        <AlertDialog v-model:open="confirmPublish">
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle
                        >{{
                            t(`Publish on ${composerChannelNames} now?`, `¿Publicar ahora en ${composerChannelNames}?`)
                        }}
                    </AlertDialogTitle>
                    <AlertDialogDescription
                        >{{
                            t(
                                'This creates a public post on your profile. It cannot be recalled from here once it is sent.',
                                'Esto crea una publicación pública en tu perfil. Una vez enviada no se puede retirar desde aquí.',
                            )
                        }}
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>{{ t('Keep editing', 'Seguir editando') }}</AlertDialogCancel>
                    <AlertDialogAction @click="submit('publish')"
                        >{{ t('Publish now', 'Publicar ahora') }}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    </WorkspaceShell>
</template>

<style scoped>
/* A day that has gone by cannot take a post: it reads as hatched, like a closed slot. */
.past-day {
    background-color: color-mix(in oklab, var(--muted) 45%, var(--background));
    background-image: repeating-linear-gradient(
        -45deg,
        transparent 0 10px,
        color-mix(in oklab, var(--border) 70%, transparent) 10px 11px
    );
}
</style>
