<script lang="ts" setup>
import type { CalendarDate } from '@internationalized/date';
import { Plus } from '@lucide/vue';
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import { usePostLabels } from '@/features/social/composables/usePostLabels';
import { formatCalendarDate } from '@/features/social/domain/calendar';
import { channelDisplayName } from '@/features/social/domain/composer';
import type { PublishingPost } from '@/features/social/domain/posts';
import { wallTime } from '@/features/social/domain/time';
import { cn } from '@/lib/utils';

const props = defineProps<{
    day: CalendarDate;
    preview: { shown: PublishingPost[]; more: number };
    zone: string;
    showNetwork: boolean;
    isToday: boolean;
    isPast: boolean;
    inCurrentMonth: boolean;
}>();

const emit = defineEmits<{ create: []; edit: [entry: PublishingPost, anchor: HTMLElement]; showWeek: [] }>();
const { t, locale } = useI18n();
const { stateLabel } = usePostLabels();
const fullDate = computed(() => formatCalendarDate(props.day, locale.value, { dateStyle: 'full' }));
const shortDate = computed(() => formatCalendarDate(props.day, locale.value, { weekday: 'short', day: 'numeric' }));
</script>

<template>
    <div
        :class="
            cn(
                inCurrentMonth && 'bg-background',
                !inCurrentMonth && 'bg-muted',
                isPast && 'past-day text-muted-foreground',
            )
        "
        class="group/day relative flex min-h-20 min-w-0 flex-col gap-1 p-1 sm:min-h-28 sm:p-2"
    >
        <Button
            :aria-current="isToday ? 'date' : undefined"
            :class="
                cn(
                    isToday &&
                        'bg-primary font-semibold text-primary-foreground hover:bg-primary/90 hover:text-primary-foreground',
                    !isToday && inCurrentMonth && 'text-foreground',
                    !isToday && !inCurrentMonth && 'text-muted-foreground',
                )
            "
            :disabled="isPast"
            class="h-auto w-fit justify-start px-1 text-left font-normal disabled:opacity-100 sm:text-sm"
            size="xs"
            variant="ghost"
            @click="emit('create')"
        >
            {{ shortDate }}<span class="sr-only">, {{ fullDate }}</span>
        </Button>
        <button
            v-for="entry in preview.shown"
            :key="entry.id"
            class="block w-full min-w-0 overflow-hidden rounded-md border bg-card px-1.5 py-1 text-left text-xs text-foreground shadow-xs hover:border-ring/60 focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
            type="button"
            @click="emit('edit', entry, $event.currentTarget as HTMLElement)"
        >
            <span class="sr-only">{{ fullDate }}, </span>
            <span class="flex min-w-0 items-center gap-1 text-muted-foreground tabular-nums">
                <span class="truncate"
                    >{{ wallTime(entry.due_at!, zone).slice(11) }} · {{ stateLabel(entry.state) }}</span
                >
                <span
                    v-if="showNetwork"
                    class="shrink-0 rounded bg-muted px-1 text-[10px] font-medium text-foreground"
                    >{{ channelDisplayName(entry.network) }}</span
                >
            </span>
            <span class="block truncate text-foreground">{{ entry.body }}</span>
        </button>
        <Button
            v-if="preview.more"
            class="w-fit justify-start px-1 text-muted-foreground"
            size="xs"
            variant="ghost"
            @click="emit('showWeek')"
        >
            {{ t('social.calendar.more', { count: preview.more })
            }}<span class="sr-only">{{ t('social.calendar.moreOpenWeek', { day: fullDate }) }}</span>
        </Button>
        <Button
            v-if="!isPast"
            :aria-label="t('social.calendar.createOn', { day: fullDate })"
            class="mt-auto ml-auto opacity-0 group-hover/day:opacity-100 focus-visible:opacity-100 max-sm:hidden"
            size="xs"
            variant="outline"
            @click="emit('create')"
        >
            <Plus data-icon="inline-start" />
            {{ t('social.calendar.new') }}
        </Button>
    </div>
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
