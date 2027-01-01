<script lang="ts" setup>
import { CalendarDate } from '@internationalized/date';
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import MonthDayCell from '@/modules/social/presentation/components/MonthDayCell.vue';
import { formatCalendarDate, plannerDates } from '@/modules/social/domain/calendar';
import type { PublishingPost } from '@/modules/social/domain/posts';

defineProps<{
    dates: CalendarDate[];
    zone: string;
    showNetwork: boolean;
    previewOf: (day: CalendarDate) => { shown: PublishingPost[]; more: number };
    isPastDay: (day: CalendarDate) => boolean;
    isToday: (day: CalendarDate) => boolean;
    isInCurrentMonth: (day: CalendarDate) => boolean;
}>();

const emit = defineEmits<{
    create: [day: CalendarDate];
    edit: [entry: PublishingPost, anchor: HTMLElement];
    showWeek: [day: CalendarDate];
}>();
const { t, locale } = useI18n();
// 7 January 2024 is a Sunday, which starts the week as the grid does.
const weekdays = computed(() =>
    plannerDates(new CalendarDate(2024, 1, 7), 'week').map((date) =>
        formatCalendarDate(date, locale.value, { weekday: 'short' }),
    ),
);
</script>

<template>
    <div aria-hidden="true" class="mb-1 grid grid-cols-7 gap-px">
        <div v-for="weekday in weekdays" :key="weekday" class="min-w-0 p-1 text-center text-xs text-muted-foreground">
            {{ weekday }}
        </div>
    </div>
    <div
        :aria-label="t('social.calendar.monthly')"
        class="grid grid-cols-7 gap-px overflow-hidden rounded-lg border bg-border"
        role="region"
    >
        <MonthDayCell
            v-for="day in dates"
            :key="day.toString()"
            :day="day"
            :in-current-month="isInCurrentMonth(day)"
            :is-past="isPastDay(day)"
            :is-today="isToday(day)"
            :preview="previewOf(day)"
            :show-network="showNetwork"
            :zone="zone"
            @create="emit('create', day)"
            @edit="(entry, anchor) => emit('edit', entry, anchor)"
            @show-week="emit('showWeek', day)"
        />
    </div>
</template>
