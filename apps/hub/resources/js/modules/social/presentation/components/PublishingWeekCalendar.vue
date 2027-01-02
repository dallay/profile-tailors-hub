<script lang="ts" setup>
import type { CalendarDate } from '@internationalized/date';
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue';
import { hourForLocalTime, TIMELINE_HOURS } from '@/modules/social/domain/calendar';
import { openSlotMinute, wallTime } from '@/modules/social/domain/time';
import { useI18n } from 'vue-i18n';
import { Plus } from '@lucide/vue';
import { refAutoReset } from '@vueuse/core';
import SocialProviderIcon from '@/components/auth/SocialProviderIcon.vue';
import { Button } from '@/components/ui/button';
import { channelDisplayName } from '@/modules/social/domain/composer';
import { cn } from '@/lib/utils';

type CalendarEntry = {
    id: string;
    network?: 'linkedin' | 'threads';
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
    /** No connected channel: no hour takes a new post. */
    locked?: boolean;
}>();

const emit = defineEmits<{
    create: [day: string, hour: number, minute: number];
    edit: [entryId: string, anchor: HTMLElement];
}>();

const viewport = ref<HTMLElement>();
const scrolling = refAutoReset(false, 800);
const now = ref(Date.now());
const focusedSlot = ref<string>();
const { t, locale } = useI18n();
const localNow = computed(() => wallTime(now.value / 1000, props.zone));
const todayKey = computed(() => localNow.value.slice(0, 10));
const currentHour = computed(() => hourForLocalTime(localNow.value.slice(11, 16)));
const currentMinute = computed(() => Number(localNow.value.slice(14, 16)));
const entriesBySlot = computed(() => {
    const slots = new Map<string, CalendarEntry[]>();
    for (const entry of props.entries) {
        if (!entry.due_at || entry.state === 'cancelled') continue;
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

/** An hour fits two posts, or one post and the link to the rest. */
function collapsedCount(date: CalendarDate, hour: number) {
    return slotEntries(date, hour).length > 2 ? 1 : 2;
}

function visibleEntries(date: CalendarDate, hour: number) {
    const entries = slotEntries(date, hour);
    return isExpanded(date, hour) ? entries : entries.slice(0, collapsedCount(date, hour));
}

function hiddenEntryCount(date: CalendarDate, hour: number) {
    return Math.max(0, slotEntries(date, hour).length - collapsedCount(date, hour));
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

/** The first minute of an hour a post can still take, or null once the hour has no time left. */
function openMinute(date: CalendarDate, hour: number): number | null {
    const dateKey = date.toString();
    if (props.locked || dateKey < todayKey.value) return null;
    return openSlotMinute(dateKey, hour, props.zone, now.value);
}

function isPastSlot(date: CalendarDate, hour: number) {
    return openMinute(date, hour) === null;
}

/** The hour the clock is in shades only the time already gone, up to the current-time line. */
function isCurrentHour(date: CalendarDate, hour: number) {
    return isToday(date) && currentHour.value === hour;
}

function createAt(date: CalendarDate, hour: number) {
    const minute = openMinute(date, hour);
    if (minute !== null) emit('create', date.toString(), hour, minute);
}

function slotLabel(date: CalendarDate, hour: number) {
    const day = formatDate(date, { weekday: 'long', month: 'long', day: 'numeric', year: 'numeric' });
    const minute = openMinute(date, hour) ?? 0;
    const time = new Intl.DateTimeFormat(locale.value, { hour: 'numeric', minute: '2-digit', timeZone: 'UTC' }).format(
        new Date(Date.UTC(2026, 0, 1, hour, minute)),
    );
    return t('social.calendar.createAt', { day, time });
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
    void nextTick(revealToday);
});
onUnmounted(() => clearInterval(clockTimer));
</script>

<template>
    <section
        ref="viewport"
        :aria-label="t('social.calendar.weekly')"
        :data-scrolling="scrolling || undefined"
        class="week-scroll min-h-96 max-h-[70vh] overflow-auto rounded-xl border bg-background"
        @scroll.passive="scrolling = true"
    >
        <table :aria-label="t('social.calendar.weekly')" class="block min-w-[888px]" role="grid">
            <thead class="sticky top-0 z-30 block bg-background">
                <tr
                    :style="{ gridTemplateColumns: `48px repeat(${dates.length}, minmax(120px, 1fr))` }"
                    class="grid border-b"
                    role="row"
                >
                    <th class="sticky left-0 z-40 border-r bg-background font-normal" role="columnheader" scope="col">
                        <span class="sr-only">{{ t('social.calendar.time') }}</span>
                    </th>
                    <th
                        v-for="date in dates"
                        :key="date.toString()"
                        :aria-current="isToday(date) ? 'date' : undefined"
                        :class="
                            cn(
                                isToday(date) && 'border-b-2 border-b-foreground font-semibold text-foreground',
                                !isToday(date) && 'text-muted-foreground',
                            )
                        "
                        class="min-w-0 border-r p-2 text-center font-normal last:border-r-0"
                        role="columnheader"
                        scope="col"
                    >
                        <span class="block truncate font-medium">
                            {{ formatDate(date, { weekday: 'long', day: 'numeric' }) }}
                        </span>
                    </th>
                </tr>
            </thead>
            <tbody class="block">
                <tr
                    v-for="hour in TIMELINE_HOURS"
                    :key="hour"
                    :style="{ gridTemplateColumns: `48px repeat(${dates.length}, minmax(120px, 1fr))` }"
                    class="grid h-24 border-b last:border-b-0"
                    role="row"
                >
                    <th
                        class="sticky left-0 z-20 border-r bg-background pr-1 pt-1 text-right align-top text-xs font-normal text-muted-foreground"
                        role="rowheader"
                        scope="row"
                    >
                        <span v-if="hour % 2 === 0">{{ formatHour(hour) }}</span>
                        <span v-else class="sr-only">{{ formatHour(hour) }}</span>
                    </th>
                    <td
                        v-for="date in dates"
                        :key="`${date.toString()}-${hour}`"
                        :class="
                            cn(
                                'bg-background',
                                isPastSlot(date, hour) && 'past-slot cursor-not-allowed',
                                isExpanded(date, hour) && 'overflow-y-auto',
                                !isExpanded(date, hour) && 'overflow-hidden',
                            )
                        "
                        class="group/slot relative min-w-0 border-r p-0 last:border-r-0"
                        role="gridcell"
                    >
                        <button
                            :aria-label="slotLabel(date, hour)"
                            :data-calendar-slot="`${date.toString()}-${hour}`"
                            :disabled="isPastSlot(date, hour)"
                            :tabindex="slotTabIndex(date, hour)"
                            class="absolute inset-0 z-0 flex size-full items-end justify-end rounded-none bg-transparent p-1.5 outline-none hover:bg-muted/40 focus-visible:z-20 focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset focus-visible:outline-2 focus-visible:outline-solid focus-visible:-outline-offset-2 focus-visible:outline-transparent disabled:pointer-events-none"
                            type="button"
                            @click="createAt(date, hour)"
                            @keydown="moveSlotFocus($event, date, hour)"
                        >
                            <span
                                v-if="!isPastSlot(date, hour)"
                                aria-hidden="true"
                                class="items-center gap-1 rounded-md border bg-background px-2 py-1 text-xs font-medium text-foreground shadow-xs hidden group-focus-within/slot:flex group-hover/slot:flex"
                            >
                                <Plus class="size-3" />
                                {{ t('social.calendar.new') }}
                            </span>
                        </button>
                        <div
                            v-if="isCurrentHour(date, hour) && !isPastSlot(date, hour)"
                            :style="{ height: `${(currentMinute * 96) / 60}px` }"
                            aria-hidden="true"
                            class="past-slot pointer-events-none absolute inset-x-0 top-0 z-[1]"
                        />
                        <div
                            v-if="isToday(date) && currentHour === hour"
                            :style="{ top: `${(currentMinute * 96) / 60}px` }"
                            aria-hidden="true"
                            class="pointer-events-none absolute inset-x-0 z-[5] border-t-2 border-primary"
                        />

                        <button
                            v-for="entry in visibleEntries(date, hour)"
                            :key="entry.id"
                            class="group relative z-10 mx-1 mt-1 flex w-[calc(100%-0.5rem)] min-w-0 flex-col overflow-hidden rounded-md border bg-card px-1.5 py-1 text-left text-[11px] leading-4 shadow-xs transition-colors hover:border-ring/60 focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
                            type="button"
                            @click.stop="emit('edit', entry.id, $event.currentTarget as HTMLElement)"
                        >
                            <span class="sr-only">{{ formatDate(date, { dateStyle: 'full' }) }}, </span>
                            <span
                                class="flex min-w-0 items-center gap-1 text-muted-foreground group-hover:text-foreground"
                            >
                                <SocialProviderIcon
                                    v-if="entry.network"
                                    :provider="entry.network"
                                    aria-hidden="true"
                                    class="size-3 shrink-0"
                                />
                                <span class="sr-only"
                                    >{{ entry.network ? channelDisplayName(entry.network) : networkName }},
                                </span>
                                <span class="shrink-0 font-medium tabular-nums">{{ formatEntryTime(entry) }}</span>
                                <span class="truncate">· {{ stateLabel(entry.state) }}</span>
                            </span>
                            <span class="truncate text-foreground">{{ entry.body }}</span>
                        </button>
                        <Button
                            v-if="hiddenEntryCount(date, hour)"
                            :aria-expanded="isExpanded(date, hour)"
                            class="relative z-10 mx-1 mt-0.5 h-5 text-muted-foreground"
                            size="xs"
                            variant="ghost"
                            @click.stop="toggleSlot(date, hour)"
                        >
                            <template v-if="isExpanded(date, hour)">{{ t('social.calendar.showFewer') }}</template>
                            <template v-else>{{
                                t('social.calendar.moreScheduled', { count: hiddenEntryCount(date, hour) })
                            }}</template>
                        </Button>
                    </td>
                </tr>
            </tbody>
        </table>
    </section>
</template>

<style scoped>
.week-scroll {
    --scroll-thumb: color-mix(in oklab, var(--muted-foreground) 45%, transparent);
    scrollbar-width: thin;
    scrollbar-color: transparent transparent;
}

/* scrollbar-color is inherited: an expanded hour keeps its own bar, or its extra posts look cut off. */
.week-scroll[data-scrolling],
.week-scroll td {
    scrollbar-width: thin;
    scrollbar-color: var(--scroll-thumb) transparent;
}

/* A time that has gone by cannot take a post: it reads as hatched, like a closed slot. */
.past-slot {
    background-color: color-mix(in oklab, var(--muted) 45%, transparent);
    background-image: repeating-linear-gradient(
        -45deg,
        transparent 0 10px,
        color-mix(in oklab, var(--border) 70%, transparent) 10px 11px
    );
}
</style>
