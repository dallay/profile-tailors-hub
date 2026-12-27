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
import { ChevronLeft, ChevronRight, Plus } from '@lucide/vue';
import { computed, ref, shallowRef, onUnmounted, onMounted, watch } from 'vue';
import { Button, buttonVariants } from '@/components/ui/button';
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
import { dayPreview, movePlannerDate, plannerDates, undatedDrafts } from '@/lib/publishing-calendar';
import { instant, wallTime } from '@/lib/publishing-time';
import { refreshPublishingData, submitPublishingRequest } from '@/lib/publishing-delivery-target';
import { deliveryError } from '@/lib/publishing-errors';
import { listTabViews, postList, postListTabs, type ListView } from '@/lib/publishing-lists';
import { confirmsBeforePublishing, postText, type PublishingCapability } from '@/lib/publishing-composer';
import { publishingViewFromUrl, type PublishingView } from '@/lib/application-navigation';
import { t } from '@/lib/locale';
import { cn } from '@/lib/utils';
import WorkspaceShell from './Workspaces/WorkspaceShell.vue';

type Entry = {
    idea: boolean;
    media_id: string | null;
    id: string;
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
    posts: Entry[];
    transfers: TransferOverview;
    accounts: ChannelAccount[];
    accountShares: ShareRequest[];
    network: 'linkedin' | 'threads';
    csrfToken: string;
    connected: boolean;
    driver: string;
    deliveryTarget: 'live' | 'wiremock' | 'simulated' | null;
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
const networkName = computed(() => (props.network === 'threads' ? 'Threads' : 'LinkedIn'));
const calendarModes: CalendarMode[] = ['list', 'week', 'month'];
const busy = ref(false),
    open = ref(false),
    error = ref(''),
    body = ref(''),
    local = ref('');
const text = computed(() => postText(body.value, props.capabilities));
const unsendable = computed(() => text.value.empty || text.value.over);
/** A post is sent through its author's own connection, so only the author sends it. */
const canSend = computed(() => !selected.value || selected.value.can_publish);
const composerPanel = ref<'edit' | 'preview'>('edit');
const confirmPublish = ref(false);
const previewWhen = computed(() => (local.value ? `${local.value.replace('T', ' ')} · ${zone.value}` : undefined));
const selected = ref<Entry>();
let requestKey = '';
const zone = ref(Intl.DateTimeFormat().resolvedOptions().timeZone);
const zones = [...new Set([zone.value, 'UTC', ...Intl.supportedValuesOf('timeZone')])];
const view = ref(publishingViewFromUrl(page.url));
const showCalendarModes = computed(() => calendarModes.some((mode) => mode === view.value));
// Mirrors the server: Queue takes the earliest listed slot that no other pending post of the
// reader holds. Teammates' shared posts go out from their own author's queue.
const nextFreeSlot = computed(() =>
    props.upcomingSlots.find(
        (at) =>
            !props.posts.some(
                (post) =>
                    post.mine &&
                    post.id !== selected.value?.id &&
                    post.due_at === at &&
                    ['scheduled', 'queued', 'publishing'].includes(post.state),
            ),
    ),
);
watch(
    () => page.url,
    (url) => {
        view.value = publishingViewFromUrl(url);
    },
);
const listView = computed<ListView>(
    () =>
        (['ideas', 'drafts', 'queue', 'published', 'attention'] as const).find(
            (candidate) => candidate === view.value,
        ) ?? 'list',
);
const entries = computed(() => postList(props.posts, listView.value));
const listTabs = computed(() => postListTabs(props.posts));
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
const localPosts = computed(() => props.posts.filter((post) => !post.idea));
const hasLocalMetrics = computed(() => localPosts.value.some((post) => post.state !== 'mocked'));
const insightsMetrics = computed(() => [
    {
        label: t('Posts in queue', 'Publicaciones en cola'),
        value: localPosts.value.filter((post) => ['queued', 'scheduled', 'publishing'].includes(post.state)).length,
    },
    {
        label: t('Published posts', 'Publicaciones enviadas'),
        value: localPosts.value.filter((post) => post.state === 'published').length,
    },
    {
        label: t('Drafts', 'Borradores'),
        value: localPosts.value.filter((post) => post.state === 'draft').length,
    },
]);
const reportRows = computed(() => [
    {
        label: t('Drafts', 'Borradores'),
        value: localPosts.value.filter((post) => post.state === 'draft').length,
    },
    {
        label: t('Scheduled', 'Programadas'),
        value: localPosts.value.filter((post) => post.state === 'scheduled').length,
    },
    {
        label: t('Queued', 'En cola'),
        value: localPosts.value.filter((post) => ['queued', 'publishing'].includes(post.state)).length,
    },
    {
        label: t('Published', 'Publicadas'),
        value: localPosts.value.filter((post) => post.state === 'published').length,
    },
    {
        label: t('Failed', 'Fallidas'),
        value: localPosts.value.filter((post) => post.state === 'failed').length,
    },
    {
        label: t('Uncertain', 'Por revisar'),
        value: localPosts.value.filter((post) => post.state === 'uncertain').length,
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
            return t('Posts on ', 'Publicaciones en ') + networkName.value;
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
const hasVisibleCalendarEntries = computed(() => dates.value.some((date) => calendar.value.has(date.toString())));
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
function previewOf(day: CalendarDate) {
    return dayPreview(calendar.value.get(day.toString()) ?? [], monthDayLimit);
}
function showWeekOf(day: CalendarDate) {
    cursor.value = day;
    setView('week');
}
function goToday() {
    cursor.value = todayDate.value;
}
function setView(next: PublishingView) {
    router.get(
        '/w/' + props.activeWorkspace.id + '/publishing',
        { view: next, network: props.network },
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
    body.value = entry?.body ?? '';
    local.value = entry?.due_at
        ? wallTime(entry.due_at, zone.value)
        : day
          ? `${day}T${String(hour ?? 9).padStart(2, '0')}:00`
          : '';
    open.value = true;
}
function publishNow() {
    if (confirmsBeforePublishing(props.deliveryTarget)) confirmPublish.value = true;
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
        if (
            !open.value &&
            !document.hidden &&
            props.posts.some((p) => ['scheduled', 'queued', 'publishing'].includes(p.state))
        )
            refresh();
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
        const data: Record<string, string | number | null> = {
            action,
            body: body.value,
            zone: zone.value,
            request_key: requestKey,
            driver: props.driver,
        };
        if (selected.value) {
            data.id = selected.value.id;
            data.revision = selected.value.revision;
        }
        if (mediaId.value) data.media_id = mediaId.value;
        if (due) data.due = due;
        const endpoint = ['connect', 'disconnect'].includes(action) ? action : 'posts';
        const result = await submitPublishingRequest(
            (payload) => post(base.value + endpoint + '?network=' + props.network, payload, props.csrfToken),
            data,
            props.deliveryTarget,
        );
        if (result.next) {
            window.location.assign(result.next);
            return;
        }
        if (action === 'schedule') cursor.value = calendarDate(local.value.slice(0, 10));
        if (endpoint === 'posts') open.value = false;
        if (action === 'idea') setView('ideas');
        else if (action === 'save') setView('drafts');
        else if (action === 'queue') setView('queue');
        else if (action === 'publish') setView('queue');
        else if (action === 'schedule') setView('week');
        else refresh();
    } catch (reason) {
        error.value =
            reason instanceof RequestError && reason.status === 403
                ? t(
                      'Only its author can send this post, and only its author or an owner can cancel or delete it.',
                      'Solo su autor puede enviar esta publicación, y solo su autor o un propietario pueden cancelarla o eliminarla.',
                  )
                : t(
                      'Could not confirm the change. Refresh before retrying.',
                      'No se pudo confirmar el cambio. Actualiza antes de reintentar.',
                  );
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
            <Button
                v-if="driver !== 'disabled'"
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
                <select
                    v-model="zone"
                    class="h-9 max-w-full rounded-md border bg-background px-3 text-sm"
                    :aria-label="t('Time zone', 'Zona horaria')"
                >
                    <option v-for="item in zones" :key="item">{{ item }}</option>
                </select>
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
            <PublishingPreferences :schedule="schedule" :workspace-id="activeWorkspace.id" :network="network" />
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
            <div class="min-w-0">
                <p v-if="!hasVisibleCalendarEntries" class="mb-2 text-sm text-muted-foreground" role="status">
                    {{ t('No scheduled posts in this period.', 'No hay publicaciones programadas en este período.') }}
                </p>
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
                    <div class="grid grid-cols-7 gap-px overflow-hidden rounded-lg border bg-border">
                        <div
                            v-for="day in dates"
                            :key="day.toString()"
                            class="flex min-h-20 min-w-0 flex-col gap-1 bg-background p-1 sm:min-h-24 sm:p-2"
                        >
                            <button
                                type="button"
                                class="w-fit rounded px-1 text-left text-xs hover:bg-muted sm:text-sm"
                                :class="
                                    cn(
                                        isToday(day) && 'font-bold text-brand-red-text',
                                        !isToday(day) && isInCurrentMonth(day) && 'text-foreground',
                                        !isToday(day) && !isInCurrentMonth(day) && 'text-muted-foreground',
                                    )
                                "
                                :aria-current="isToday(day) ? 'date' : undefined"
                                :aria-label="formatCalendarDate(day, { dateStyle: 'full' })"
                                @click="editor(undefined, day.toString())"
                            >
                                {{ formatCalendarDate(day, { weekday: 'short', day: 'numeric' }) }}
                            </button>
                            <button
                                v-for="entry in previewOf(day).shown"
                                :key="entry.id"
                                type="button"
                                class="block w-full min-w-0 overflow-hidden rounded bg-primary/10 px-1 py-1 text-left text-xs"
                                :aria-label="`${formatCalendarDate(day, { dateStyle: 'full' })}, ${wallTime(entry.due_at!, zone).slice(11)}, ${label(entry.state)}: ${entry.body}`"
                                @click="editor(entry)"
                            >
                                <span class="block truncate"
                                    >{{ wallTime(entry.due_at!, zone).slice(11) }} · {{ label(entry.state) }}</span
                                >
                                <span class="block truncate text-foreground">{{ entry.body }}</span>
                            </button>
                            <button
                                v-if="previewOf(day).more"
                                type="button"
                                class="w-fit rounded px-1 text-left text-xs font-medium text-muted-foreground hover:bg-muted hover:text-foreground"
                                :aria-label="
                                    t(
                                        `${previewOf(day).more} more posts on ${formatCalendarDate(day, { dateStyle: 'full' })}; open the week`,
                                        `${previewOf(day).more} publicaciones más el ${formatCalendarDate(day, { dateStyle: 'full' })}; abrir la semana`,
                                    )
                                "
                                @click="showWeekOf(day)"
                            >
                                {{ t('+{n} more', '+{n} más').replace('{n}', String(previewOf(day).more)) }}
                            </button>
                            <button
                                type="button"
                                class="mt-auto inline-flex size-6 items-center justify-center self-start rounded text-muted-foreground hover:bg-muted"
                                :aria-label="
                                    t('Create draft for ', 'Crear borrador para ') +
                                    formatCalendarDate(day, { dateStyle: 'full' })
                                "
                                @click="editor(undefined, day.toString())"
                            >
                                <Plus class="size-4" />
                            </button>
                        </div>
                    </div>
                </template>
            </div>
            <aside class="grid content-start gap-2" :aria-label="t('Drafts without a date', 'Borradores sin fecha')">
                <h2 class="text-sm font-semibold">
                    {{ t('Drafts without a date', 'Borradores sin fecha') }}
                    <span class="font-normal text-muted-foreground tabular-nums">{{ undated.length }}</span>
                </h2>
                <p v-if="!undated.length" class="text-sm text-muted-foreground">
                    {{
                        t(
                            'Every draft has a time. New drafts without one appear here.',
                            'Todos los borradores tienen hora. Los nuevos sin hora aparecerán aquí.',
                        )
                    }}
                </p>
                <ul v-else class="grid max-h-[28rem] gap-1 overflow-y-auto">
                    <li v-for="entry in undated" :key="entry.id">
                        <button
                            type="button"
                            class="w-full rounded-md border bg-background px-2 py-1.5 text-left text-sm hover:bg-muted"
                            :aria-label="t('Open draft: ', 'Abrir borrador: ') + entry.body"
                            @click="editor(entry)"
                        >
                            <span class="line-clamp-2 break-words">{{ entry.body }}</span>
                        </button>
                    </li>
                </ul>
            </aside>
        </section>
        <PublishingQueue
            v-else-if="view === 'queue'"
            :entries="entries"
            :slots="upcomingSlots"
            :zone="zone"
            :schedule-enabled="schedule.enabled && schedule.slots.length > 0"
            :preferences-href="`/w/${activeWorkspace.id}/publishing?view=preferences&network=${network}`"
            :state-label="label"
            :error-label="errorText"
            @create="createAtLocalTime"
            @edit="editEntry"
        />
        <div v-else class="grid gap-3">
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
                class="flex w-full flex-wrap items-center justify-between gap-3 p-4 text-left hover:bg-muted/50"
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
                <Badge v-if="entry.visibility === 'private'" variant="outline">{{ t('Private', 'Privada') }}</Badge>
                <Badge :variant="entry.state === 'failed' ? 'destructive' : 'secondary'">{{
                    entry.idea ? t('Idea', 'Idea') : label(entry.state)
                }}</Badge>
            </button>
            <Empty v-if="!entries.length" class="rounded-xl border">
                <EmptyHeader>
                    <EmptyTitle as="h2">{{ emptyState[0] }}</EmptyTitle>
                    <EmptyDescription>{{ emptyState[1] }}</EmptyDescription>
                </EmptyHeader>
            </Empty>
        </div>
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
                    <DialogDescription
                        >{{
                            selected?.state === 'mocked'
                                ? t(
                                      'WireMock accepted this test; no public post was created.',
                                      'WireMock aceptó esta prueba; no se creó una publicación pública.',
                                  )
                                : props.deliveryTarget === 'wiremock'
                                  ? t(
                                        'WireMock test only; no public post will be created.',
                                        'Solo es una prueba de WireMock; no se creará una publicación pública.',
                                    )
                                  : props.deliveryTarget === null
                                    ? t(
                                          'Provider configuration is incomplete.',
                                          'La configuración del proveedor está incompleta.',
                                      )
                                    : driver === 'simulated'
                                      ? t('Simulation only', 'Solo simulación')
                                      : t('Public post on ', 'Publicación pública en ') + networkName
                        }}
                        · {{ zone }}</DialogDescription
                    ></DialogHeader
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
                        <textarea
                            v-model="body"
                            rows="7"
                            :readonly="!editable"
                            :aria-label="t('Post text', 'Texto')"
                            :aria-invalid="text.over || undefined"
                            aria-describedby="post-text-count"
                            class="w-full rounded-lg border p-3"
                            :placeholder="t('What would you like to share?', '¿Qué quieres compartir?')"
                        />
                        <div
                            id="post-text-count"
                            aria-live="polite"
                            :class="
                                cn(
                                    'text-right text-xs text-muted-foreground',
                                    text.over && 'font-medium text-brand-destructive-text',
                                )
                            "
                        >
                            {{ text.count }} / {{ text.max }}
                            <span v-if="text.over">
                                ·
                                {{
                                    t(
                                        `${text.count - text.max} characters over the ${networkName} limit`,
                                        `${text.count - text.max} caracteres por encima del límite de ${networkName}`,
                                    )
                                }}</span
                            >
                        </div>
                        <template v-if="editable">
                            <label v-if="canSend" class="grid min-w-0 gap-2 text-sm"
                                >{{ t('Schedule for', 'Programar para')
                                }}<input v-model="local" type="datetime-local" class="min-w-0 rounded-md border p-2"
                            /></label>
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
                    <div :class="cn('bg-muted/30 p-4 lg:border-l', composerPanel !== 'preview' && 'hidden lg:block')">
                        <PublishingPostPreview
                            :network="network"
                            :body="body"
                            :image-src="mediaId ? mediaBase + '/' + mediaId : undefined"
                            :when="previewWhen"
                        />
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
                        <p v-else-if="!connected" class="text-sm">
                            {{ t('Connect a profile to publish.', 'Conecta un perfil para publicar.') }}
                        </p>
                        <p v-else-if="nextFreeSlot" class="text-sm text-muted-foreground">
                            {{
                                t(
                                    'Add to queue uses the next free slot: ',
                                    'Añadir a la cola usa el próximo hueco libre: ',
                                )
                            }}{{ wallTime(nextFreeSlot, zone).replace('T', ' ') }}
                        </p>
                        <p v-else-if="schedule.enabled && schedule.slots.length" role="status" class="text-sm">
                            {{
                                t(
                                    'No free posting slot in the next 14 days. Schedule an exact time instead.',
                                    'No hay huecos libres en los próximos 14 días. Programa una hora exacta.',
                                )
                            }}
                        </p>
                        <p v-else role="status" class="text-sm">
                            {{
                                t(
                                    'Add to queue needs posting times. Set them in Preferences.',
                                    'Añadir a la cola necesita horarios. Configúralos en Preferencias.',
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
                                v-if="connected && canSend"
                                variant="outline"
                                :disabled="busy || unsendable || !nextFreeSlot"
                                @click="submit('queue')"
                                >{{
                                    props.deliveryTarget === 'wiremock'
                                        ? t('Queue WireMock test', 'Encolar prueba WireMock')
                                        : t('Add to queue', 'Añadir a la cola')
                                }}</Button
                            >
                            <Button
                                v-if="canSend"
                                variant="outline"
                                :disabled="busy || !connected || unsendable"
                                @click="publishNow"
                                >{{
                                    props.deliveryTarget === 'wiremock'
                                        ? t('Run WireMock test', 'Ejecutar prueba WireMock')
                                        : t('Publish now', 'Publicar ahora')
                                }}</Button
                            >
                            <Button
                                v-if="canSend"
                                :disabled="busy || !connected || !local || unsendable"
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
                        t(`Publish on ${networkName} now?`, `¿Publicar ahora en ${networkName}?`)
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
