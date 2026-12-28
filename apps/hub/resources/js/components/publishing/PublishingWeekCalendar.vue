<script setup lang="ts">
import type { CalendarDate } from '@internationalized/date';
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue';
import { hourForLocalTime, TIMELINE_HOURS } from '@/lib/publishing-calendar';
import { instant, wallTime } from '@/lib/publishing-time';
import { t } from '@/lib/locale';
import { cn } from '@/lib/utils';
import { Button } from '@/components/ui/button';

type CalendarEntry = {
    id: string;
    network?: 'linkedin' | 'threads';
    idea: boolean;
    body: string;
    state: string;
    due_at: number | null;
};

const props = defineProps<{
    dates: CalendarDate[];
    entries: CalendarEntry[];
    zone: string;
    networkName: string;
    stateLabel: (state: string) => string;
}>();

const emit = defineEmits<{
    create: [day: string, hour: number];
    edit: [entryId: string];
}>();

const viewport = ref<HTMLElement>();
const now = ref(Date.now());
const focusedSlot = ref<string>();
const locale = computed(() => t('en-US', 'es-ES'));
const localNow = computed(() => wallTime(now.value / 1000, props.zone));
const todayKey = computed(() => localNow.value.slice(0, 10));
const currentHour = computed(() => hourForLocalTime(localNow.value.slice(11, 16)));
const currentMinute = computed(() => Number(localNow.value.slice(14, 16)));
const entriesBySlot = computed(() => {
    const slots = new Map<string, CalendarEntry[]>();
    for (const entry of props.entries) {
        if (!entry.due_at || entry.idea || entry.state === 'cancelled') continue;
        const local = wallTime(entry.due_at, props.zone);
        const hour = hourForLocalTime(local.slice(11, 16));
        if (hour === null) continue;
        const key = `${local.slice(0, 10)}#${hour}`;
        const slot = slots.get(key) ?? [];
        slot.push(entry);
        slots.set(key, slot);
    }
    for (const slot of slots.values()) slot.sort((left, right) => (left.due_at ?? 0) - (right.due_at ?? 0));
    return slots;
});
const firstAvailableSlot = computed(() => {
    for (const date of props.dates) {
        for (const hour of TIMELINE_HOURS) {
            if (!isPastSlot(date, hour)) return slotKey(date, hour);
        }
    }
    return undefined;
});
const activeSlot = computed(() => {
    if (focusedSlot.value) {
        const [dateKey, hourValue] = focusedSlot.value.split('#');
        const date = props.dates.find((item) => item.toString() === dateKey);
        const hour = Number(hourValue);
        if (date && !isPastSlot(date, hour)) return focusedSlot.value;
    }
    return firstAvailableSlot.value;
});

function slotKey(date: CalendarDate, hour: number) {
    return `${date.toString()}#${hour}`;
}

function slotEntries(date: CalendarDate, hour: number) {
    return entriesBySlot.value.get(slotKey(date, hour)) ?? [];
}

// An hour shows two posts; the rest open in place, so every post stays reachable.
const expandedSlots = ref(new Set<string>());

function isExpanded(date: CalendarDate, hour: number) {
    return expandedSlots.value.has(slotKey(date, hour));
}

function toggleSlot(date: CalendarDate, hour: number) {
    const next = new Set(expandedSlots.value);
    const key = slotKey(date, hour);
    if (!next.delete(key)) next.add(key);
    expandedSlots.value = next;
}

function visibleEntries(date: CalendarDate, hour: number) {
    const entries = slotEntries(date, hour);
    return isExpanded(date, hour) ? entries : entries.slice(0, 2);
}

function hiddenEntryCount(date: CalendarDate, hour: number) {
    return Math.max(0, slotEntries(date, hour).length - 2);
}

function formatDate(date: CalendarDate, options: Intl.DateTimeFormatOptions) {
    return new Intl.DateTimeFormat(locale.value, { ...options, timeZone: 'UTC' }).format(date.toDate('UTC'));
}

function formatHour(hour: number) {
    return new Intl.DateTimeFormat(locale.value, { hour: 'numeric', timeZone: 'UTC' }).format(
        new Date(Date.UTC(2026, 0, 1, hour)),
    );
}

function formatEntryTime(entry: CalendarEntry) {
    if (!entry.due_at) return '';
    return new Intl.DateTimeFormat(locale.value, {
        hour: 'numeric',
        minute: '2-digit',
        timeZone: props.zone,
    }).format(new Date(entry.due_at * 1000));
}

function isToday(date: CalendarDate) {
    return date.toString() === todayKey.value;
}

function isPastSlot(date: CalendarDate, hour: number) {
    const dateKey = date.toString();
    if (dateKey < todayKey.value) return true;
    if (dateKey > todayKey.value) return false;

    const local = `${date.toString()}T${String(hour).padStart(2, '0')}:00`;
    const timestamp = instant(local, props.zone);
    return timestamp === null || timestamp * 1000 <= now.value + 5 * 60_000;
}

function slotLabel(date: CalendarDate, hour: number) {
    const day = formatDate(date, { weekday: 'long', month: 'long', day: 'numeric', year: 'numeric' });
    return t(`Create post on ${day} at ${formatHour(hour)}`, `Crear publicación el ${day} a las ${formatHour(hour)}`);
}

function slotTabIndex(date: CalendarDate, hour: number) {
    return slotKey(date, hour) === activeSlot.value ? 0 : -1;
}

async function moveSlotFocus(event: KeyboardEvent, date: CalendarDate, hour: number) {
    const dayIndex = props.dates.findIndex((item) => item.toString() === date.toString());
    const movement: Record<string, [number, number]> = {
        ArrowLeft: [0, -1],
        ArrowRight: [0, 1],
        ArrowUp: [-1, 0],
        ArrowDown: [1, 0],
    };
    const offset = movement[event.key];
    if (!offset) return;
    event.preventDefault();

    const nextHour = hour + offset[0];
    const nextDate = props.dates[dayIndex + offset[1]];
    if (!nextDate || nextHour < 0 || nextHour > 23 || isPastSlot(nextDate, nextHour)) return;

    focusedSlot.value = slotKey(nextDate, nextHour);
    await nextTick();
    viewport.value?.querySelector<HTMLElement>(`[data-calendar-slot="${nextDate.toString()}-${nextHour}"]`)?.focus();
}

function revealToday() {
    const element = viewport.value;
    const dayIndex = props.dates.findIndex((date) => isToday(date));
    if (!element || dayIndex < 0) return;

    const dayWidth = (element.scrollWidth - 48) / props.dates.length;
    const todayStart = 48 + dayIndex * dayWidth;
    const todayEnd = todayStart + dayWidth;
    const visibleStart = element.scrollLeft;
    const visibleEnd = visibleStart + element.clientWidth;
    if (todayStart < visibleStart + 48) element.scrollLeft = Math.max(0, todayStart - 48);
    else if (todayEnd > visibleEnd) element.scrollLeft = todayEnd - element.clientWidth;

    const hour = currentHour.value;
    if (hour !== null) element.scrollTop = Math.max(0, hour * 96 - Math.round(element.clientHeight * 0.2));
}

watch(
    () => `${props.zone}:${props.dates.map((date) => date.toString()).join(',')}`,
    () => nextTick(revealToday),
    { immediate: true },
);

let clockTimer: ReturnType<typeof setInterval>;
onMounted(() => {
    clockTimer = setInterval(() => {
        now.value = Date.now();
    }, 60_000);
    nextTick(revealToday);
});
onUnmounted(() => clearInterval(clockTimer));
</script>

<template>
    <div
        ref="viewport"
        class="min-h-96 max-h-[70vh] overflow-auto rounded-lg border"
        role="region"
        :aria-label="t('Weekly publishing calendar', 'Calendario semanal de publicaciones')"
    >
        <div
            role="table"
            class="min-w-[888px]"
            :aria-label="t('Weekly publishing calendar', 'Calendario semanal de publicaciones')"
        >
            <div
                role="row"
                class="sticky top-0 z-30 grid border-b bg-background"
                :style="{ gridTemplateColumns: `48px repeat(${dates.length}, minmax(120px, 1fr))` }"
            >
                <div role="columnheader" class="sticky left-0 z-40 border-r bg-background">
                    <span class="sr-only">{{ t('Time', 'Hora') }}</span>
                </div>
                <div
                    v-for="date in dates"
                    :key="date.toString()"
                    role="columnheader"
                    class="min-w-0 border-r p-2 text-center last:border-r-0"
                    :aria-current="isToday(date) ? 'date' : undefined"
                    :class="
                        cn(
                            isToday(date) && 'border-b-2 border-b-primary bg-muted/40 text-brand-red-text',
                            !isToday(date) && 'text-muted-foreground',
                        )
                    "
                >
                    <span class="block truncate font-medium">
                        {{ formatDate(date, { weekday: 'long', day: 'numeric' }) }}
                    </span>
                </div>
            </div>
            <div
                v-for="hour in TIMELINE_HOURS"
                :key="hour"
                role="row"
                class="grid h-24 border-b last:border-b-0"
                :style="{ gridTemplateColumns: `48px repeat(${dates.length}, minmax(120px, 1fr))` }"
            >
                <div
                    role="rowheader"
                    class="sticky left-0 z-20 border-r bg-background pr-1 pt-1 text-right text-xs text-muted-foreground"
                >
                    <span v-if="hour % 2 === 0">{{ formatHour(hour) }}</span>
                    <span v-else class="sr-only">{{ formatHour(hour) }}</span>
                </div>
                <div
                    v-for="date in dates"
                    :key="`${date.toString()}-${hour}`"
                    role="cell"
                    class="relative min-w-0 border-r last:border-r-0"
                    :class="
                        cn(
                            isToday(date) && 'bg-primary/[0.02]',
                            !isToday(date) && 'bg-background',
                            isExpanded(date, hour) && 'overflow-y-auto',
                        )
                    "
                >
                    <button
                        type="button"
                        class="absolute inset-0 z-0 size-full rounded-none bg-transparent p-0 hover:bg-muted/30 focus-visible:z-20 focus-visible:ring-inset"
                        :aria-label="slotLabel(date, hour)"
                        :data-calendar-slot="`${date.toString()}-${hour}`"
                        :disabled="isPastSlot(date, hour)"
                        :tabindex="slotTabIndex(date, hour)"
                        @click="emit('create', date.toString(), hour)"
                        @keydown="moveSlotFocus($event, date, hour)"
                    />
                    <div
                        v-if="isToday(date) && currentHour === hour"
                        aria-hidden="true"
                        class="pointer-events-none absolute inset-x-0 z-[5] border-t border-primary/70"
                        :style="{ top: `${(currentMinute * 96) / 60}px` }"
                    />

                    <button
                        v-for="entry in visibleEntries(date, hour)"
                        :key="entry.id"
                        type="button"
                        class="group relative z-10 m-1 flex max-h-20 w-[calc(100%-0.5rem)] min-w-0 flex-col overflow-hidden rounded-md border bg-card px-2 py-1 text-left text-xs hover:bg-muted focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
                        @click.stop="emit('edit', entry.id)"
                    >
                        <span class="sr-only">{{ formatDate(date, { dateStyle: 'full' }) }}, </span>
                        <span class="flex min-w-0 items-center gap-1 text-muted-foreground group-hover:text-foreground">
                            <span class="shrink-0 rounded bg-primary/10 px-1 text-[10px] text-foreground">{{
                                entry.network ? (entry.network === 'threads' ? 'Threads' : 'LinkedIn') : networkName
                            }}</span>
                            <span class="truncate">{{ formatEntryTime(entry) }}</span>
                        </span>
                        <span class="line-clamp-2 font-medium leading-4 text-foreground">
                            {{ stateLabel(entry.state) }} · {{ entry.body }}
                        </span>
                    </button>
                    <Button
                        v-if="hiddenEntryCount(date, hour)"
                        variant="ghost"
                        size="xs"
                        class="relative z-10 mx-1 text-muted-foreground"
                        :aria-expanded="isExpanded(date, hour)"
                        @click.stop="toggleSlot(date, hour)"
                    >
                        <template v-if="isExpanded(date, hour)">{{ t('Show fewer', 'Mostrar menos') }}</template>
                        <template v-else>
                            +{{ hiddenEntryCount(date, hour) }}
                            {{ t('more scheduled posts', 'publicaciones programadas más') }}
                        </template>
                    </Button>
                </div>
            </div>
        </div>
    </div>
</template>
