<script setup lang="ts">
import type { MediaFile } from '@/components/publishing/MediaLibrary.vue';
import PublishingWeekCalendar from '@/components/publishing/PublishingWeekCalendar.vue';
import { CalendarDate } from '@internationalized/date';
import { router } from '@inertiajs/vue3';
import { CalendarDays, ChevronLeft, ChevronRight, Plus } from '@lucide/vue';
import { computed, ref, shallowRef, onUnmounted, onMounted } from 'vue';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { Dialog, DialogContent, DialogHeader, DialogTitle, DialogDescription } from '@/components/ui/dialog';
import { post } from '@/lib/workspace-requests';
import { movePlannerDate, plannerDates } from '@/lib/publishing-calendar';
import { instant, wallTime } from '@/lib/publishing-time';
import { t } from '@/lib/locale';
import { cn } from '@/lib/utils';
import WorkspaceShell from './Workspaces/WorkspaceShell.vue';

type Entry = {
    idea: boolean;
    media_id: number | null;
    id: number;
    revision: number;
    body: string;
    state: string;
    due_at: number | null;
    zone: string | null;
    error: string | null;
    external_id: string | null;
    driver: string;
};
const props = defineProps<{
    activeWorkspace: { id: number; name: string };
    posts: Entry[];
    media: MediaFile[];
    network: 'linkedin' | 'threads';
    csrfToken: string;
    connected: boolean;
    driver: string;
}>();
const base = computed(() => '/w/' + props.activeWorkspace.id + '/publishing/');
const mediaId = ref<number>();
const networkName = computed(() => (props.network === 'threads' ? 'Threads' : 'LinkedIn'));
const limit = computed(() => (props.network === 'threads' ? 500 : 3000));
const busy = ref(false),
    open = ref(false),
    error = ref(''),
    body = ref(''),
    local = ref('');
const selected = ref<Entry>();
let requestKey = '';
const zone = ref(Intl.DateTimeFormat().resolvedOptions().timeZone);
const zones = [...new Set([zone.value, 'UTC', ...Intl.supportedValuesOf('timeZone')])];
const view = ref<'list' | 'week' | 'month'>('list');
const entries = computed(() => props.posts.filter((p) => !p.idea));
const today = () => wallTime(Date.now() / 1000, zone.value).slice(0, 10);
const cursor = shallowRef(calendarDate(today()));
const editable = computed(
    () => !selected.value || ['draft', 'failed', 'cancelled', 'scheduled'].includes(selected.value.state),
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
function goToday() {
    cursor.value = todayDate.value;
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
        scheduled: ['Scheduled', 'Programada'],
        published: ['Published', 'Publicada'],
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
function editor(entry?: Entry, day?: string, hour?: number) {
    selected.value = entry;
    mediaId.value = entry?.media_id ?? undefined;
    requestKey = crypto.randomUUID();
    error.value = '';
    body.value = entry?.body ?? '';
    local.value = entry?.due_at
        ? wallTime(entry.due_at, zone.value)
        : day
          ? `${day}T${String(hour ?? 9).padStart(2, '0')}:00`
          : '';
    open.value = true;
}
function createFromSlot(day: string, hour: number) {
    editor(undefined, day, hour);
}
function editEntry(id: number) {
    const entry = props.posts.find((item) => item.id === id);
    if (entry) editor(entry);
}
function refresh() {
    router.reload({ only: ['posts', 'connected', 'driver', 'media'] });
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
        const data: Record<string, string | number> = {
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
        const result = await post(base.value + endpoint + '?network=' + props.network, data, props.csrfToken);
        if (result.next) {
            window.location.assign(result.next);
            return;
        }
        if (action === 'schedule') cursor.value = calendarDate(local.value.slice(0, 10));
        if (action === 'save') view.value = 'list';
        open.value = false;
        refresh();
    } catch {
        error.value = t(
            'Could not confirm the change. Refresh before retrying.',
            'No se pudo confirmar el cambio. Actualiza antes de reintentar.',
        );
    } finally {
        busy.value = false;
    }
}
</script>
<template>
    <WorkspaceShell :title="t('Publishing', 'Publicaciones')">
        <template #toolbar
            ><Button size="sm" @click="editor()"><Plus />{{ t('New post', 'Nueva publicación') }}</Button></template
        >
        <section class="flex flex-wrap items-center justify-between gap-4">
            <div>
                <h1 class="text-2xl font-semibold tracking-tight">
                    {{ t('My posts on ', 'Mis publicaciones en ') + networkName }}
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
        <div class="flex flex-wrap items-center justify-between gap-3 border-b pb-3">
            <div v-if="view !== 'list'" class="flex min-w-0 flex-wrap items-center gap-1">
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
                <div class="flex flex-wrap rounded-lg bg-muted p-1 text-foreground">
                    <Button
                        v-for="mode in ['list', 'week', 'month']"
                        :key="mode"
                        :variant="view === mode ? 'outline' : 'ghost'"
                        size="sm"
                        :aria-pressed="view === mode"
                        @click="view = mode"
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
        <div v-if="view === 'list'" class="divide-y rounded-xl border">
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
                        {{ entry.external_id }}</span
                    ></span
                >
                <Badge :variant="entry.state === 'failed' ? 'destructive' : 'secondary'">{{
                    entry.idea ? t('Idea', 'Idea') : label(entry.state)
                }}</Badge>
            </button>
            <div v-if="!entries.length" class="flex flex-col items-center gap-3 px-5 py-16 text-center">
                <CalendarDays class="size-8 text-primary" />
                <h2 class="font-semibold">
                    {{ t('No posts yet', 'Aún no hay publicaciones') }}
                </h2>
                <p class="text-sm text-muted-foreground">
                    {{
                        t(
                            'Save a draft before connecting your profile.',
                            'Puedes guardar un borrador antes de conectar tu perfil.',
                        )
                    }}
                </p>
            </div>
        </div>
        <section v-else>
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
                                    isToday(day) && 'font-bold text-primary',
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
                            v-for="entry in calendar.get(day.toString())"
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
        </section>
        <Dialog v-model:open="open"
            ><DialogContent class="max-h-[90dvh] overflow-y-auto">
                <DialogHeader
                    ><DialogTitle>{{
                        selected ? label(selected.state) : t('New post', 'Nueva publicación')
                    }}</DialogTitle>
                    <DialogDescription
                        >{{
                            driver === 'simulated'
                                ? t('Simulation only', 'Solo simulación')
                                : t('Public post on ', 'Publicación pública en ') + networkName
                        }}
                        · {{ zone }}</DialogDescription
                    ></DialogHeader
                >
                <textarea
                    v-model="body"
                    rows="7"
                    :maxlength="limit"
                    :readonly="!editable"
                    :aria-label="t('Post text', 'Texto')"
                    class="w-full rounded-lg border p-3"
                    :placeholder="t('What would you like to share?', '¿Qué quieres compartir?')"
                />
                <div class="text-right text-xs text-muted-foreground">{{ body.length }} / {{ limit }}</div>
                <p v-if="selected?.error" role="status">{{ selected.error }}</p>
                <p v-if="error" role="alert">{{ error }}</p>
                <template v-if="editable">
                    <label class="grid min-w-0 gap-2 text-sm"
                        >{{ t('Schedule for', 'Programar para')
                        }}<input v-model="local" type="datetime-local" class="min-w-0 rounded-md border p-2"
                    /></label>
                    <p v-if="!connected" class="text-sm">
                        {{ t('Connect a profile to publish.', 'Conecta un perfil para publicar.') }}
                    </p>
                    <div class="flex flex-wrap gap-2">
                        <Button variant="outline" :disabled="busy || !body.trim()" @click="submit('save')">{{
                            t('Save draft', 'Guardar borrador')
                        }}</Button>
                        <Button
                            variant="outline"
                            :disabled="busy || !connected || !body.trim()"
                            @click="submit('publish')"
                            >{{ t('Publish now', 'Publicar ahora') }}</Button
                        >
                        <Button :disabled="busy || !connected || !local || !body.trim()" @click="submit('schedule')">{{
                            t('Schedule', 'Programar')
                        }}</Button>
                    </div>
                </template>
                <Button
                    v-if="selected && ['scheduled', 'queued'].includes(selected.state)"
                    variant="ghost"
                    :disabled="busy"
                    @click="submit('cancel')"
                    >{{ t('Cancel delivery', 'Cancelar envío') }}</Button
                >
                <Button
                    v-if="selected && ['draft', 'cancelled'].includes(selected.state)"
                    variant="ghost"
                    :disabled="busy"
                    @click="submit('delete')"
                    >{{
                        selected?.idea ? t('Delete idea', 'Eliminar idea') : t('Delete draft', 'Eliminar borrador')
                    }}</Button
                >
            </DialogContent></Dialog
        >
    </WorkspaceShell>
</template>
