<script setup lang="ts">
import type { MediaFile } from '@/components/publishing/MediaLibrary.vue';
import { router } from '@inertiajs/vue3';
import { CalendarDays, ChevronLeft, ChevronRight, Plus } from '@lucide/vue';
import { computed, ref, onUnmounted, onMounted } from 'vue';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { Dialog, DialogContent, DialogHeader, DialogTitle, DialogDescription } from '@/components/ui/dialog';
import { post } from '@/lib/workspace-requests';
import { instant, wallTime } from '@/lib/publishing-time';
import { t } from '@/lib/locale';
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
const cursor = ref(today());
const editable = computed(
    () => !selected.value || ['draft', 'failed', 'cancelled', 'scheduled'].includes(selected.value.state),
);
const dates = computed(() => {
    const date = new Date(cursor.value + 'T00:00Z');
    const month = view.value === 'month';
    if (month) date.setUTCDate(1);
    const first = date.getTime() - ((date.getUTCDay() + 6) % 7) * 86400000;
    return Array.from({ length: month ? 42 : 7 }, (_, i) => new Date(first + i * 86400000).toISOString().slice(0, 10));
});
const calendar = computed(() => {
    const days = new Map<string, Entry[]>();
    for (const entry of props.posts) {
        if (!entry.due_at || entry.state === 'cancelled' || entry.idea) continue;
        const day = wallTime(entry.due_at, zone.value).slice(0, 10);
        if (!days.has(day)) days.set(day, []);
        days.get(day)?.push(entry);
    }
    return days;
});
function move(n: number) {
    const date = new Date(cursor.value + 'T00:00Z');
    if (view.value === 'month') date.setUTCMonth(date.getUTCMonth() + n, 1);
    else date.setUTCDate(date.getUTCDate() + 7 * n);
    cursor.value = date.toISOString().slice(0, 10);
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
function editor(entry?: Entry, day?: string) {
    selected.value = entry;
    mediaId.value = entry?.media_id ?? undefined;
    requestKey = crypto.randomUUID();
    error.value = '';
    body.value = entry?.body ?? '';
    local.value = entry?.due_at ? wallTime(entry.due_at, zone.value) : day ? day + 'T09:00' : '';
    open.value = true;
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
        if (action === 'schedule') cursor.value = local.value.slice(0, 10);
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
        <div class="flex flex-wrap items-center justify-between gap-2">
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
                class="max-w-full rounded-md border bg-background p-2 text-sm"
                :aria-label="t('Time zone', 'Zona horaria')"
            >
                <option v-for="item in zones" :key="item">{{ item }}</option>
            </select>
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
            <div class="mb-3 flex items-center justify-between">
                <Button size="icon" variant="outline" :aria-label="t('Previous', 'Anterior')" @click="move(-1)"
                    ><ChevronLeft
                /></Button>
                <span class="font-medium">{{
                    view === 'month' ? cursor.slice(0, 7) : dates[0] + ' – ' + dates[6]
                }}</span>
                <Button size="icon" variant="outline" :aria-label="t('Next', 'Siguiente')" @click="move(1)"
                    ><ChevronRight
                /></Button>
            </div>
            <div class="grid gap-px overflow-hidden rounded-lg border bg-border @2xl/main:grid-cols-7">
                <div v-for="day in dates" :key="day" class="min-w-0 bg-background p-2 @2xl/main:min-h-24">
                    <button
                        class="text-sm hover:underline"
                        :class="day === today() ? 'text-primary font-bold' : 'text-muted-foreground'"
                        :aria-label="day"
                        @click="editor(undefined, day)"
                    >
                        {{
                            new Date(day).toLocaleDateString(t('en', 'es'), {
                                weekday: 'short',
                                day: 'numeric',
                                month: 'short',
                                timeZone: 'UTC',
                            })
                        }}
                    </button>
                    <button
                        v-for="entry in calendar.get(day)"
                        :key="entry.id"
                        class="mt-1 block w-full truncate rounded bg-primary/10 p-1 text-left text-xs"
                        @click="editor(entry)"
                    >
                        {{ wallTime(entry.due_at!, zone).slice(11) }} · {{ label(entry.state) }} · {{ entry.body }}
                    </button>
                </div>
            </div>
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
