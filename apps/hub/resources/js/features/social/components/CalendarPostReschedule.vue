<script lang="ts" setup>
import { CalendarDate, parseDate, today } from '@internationalized/date';
import { ArrowLeft, Clock } from '@lucide/vue';
import type { DateValue } from 'reka-ui';
import { computed, ref, useId } from 'vue';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import { Calendar } from '@/components/ui/calendar';
import { instant } from '@/features/social/domain/time';

/** Picks a new wall time `YYYY-MM-DDTHH:mm` in `zone` for a post, starting from its current one. */
const props = defineProps<{ initial: string; zone: string; busy?: boolean }>();
const emit = defineEmits<{ back: []; pick: [local: string] }>();
const { t, locale } = useI18n();
const timeId = useId();

const firstDay = computed(() => today(props.zone));
const local = ref(props.initial || `${firstDay.value.toString()}T09:00`);
const day = computed(() => local.value.slice(0, 10));
const time = computed(() => local.value.slice(11, 16));
const date = computed<DateValue>(() => parseDate(day.value));
const future = computed(() => {
    const due = instant(local.value, props.zone);
    return Boolean(due && due * 1000 > Date.now());
});

function pickDay(value: DateValue | undefined) {
    if (value) local.value = `${new CalendarDate(value.year, value.month, value.day).toString()}T${time.value}`;
}

function pickTime(event: Event) {
    const value = (event.target as HTMLInputElement).value;
    if (value) local.value = `${day.value}T${value.slice(0, 5)}`;
}
</script>

<template>
    <fieldset class="flex min-w-0 flex-col">
        <legend class="sr-only">{{ t('social.post.details.rescheduleTitle') }}</legend>
        <Calendar
            :default-placeholder="date"
            :locale="locale"
            :min-value="firstDay"
            :model-value="date"
            class="mx-auto"
            @update:model-value="pickDay"
        />
        <div class="flex flex-col gap-1.5 border-t px-4 py-3">
            <label :for="timeId" class="text-xs font-medium text-muted-foreground">{{
                t('social.composer.schedule.time')
            }}</label>
            <div
                class="flex h-9 items-center gap-2 rounded-md border bg-background px-3 shadow-xs focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50"
            >
                <Clock aria-hidden="true" class="size-4 text-muted-foreground" />
                <input
                    :id="timeId"
                    :value="time"
                    class="min-w-0 flex-1 bg-transparent text-sm tabular-nums outline-none [&::-webkit-calendar-picker-indicator]:hidden"
                    step="60"
                    type="time"
                    @change="pickTime"
                    @input="pickTime"
                />
                <span class="truncate text-xs text-muted-foreground">{{ zone }}</span>
            </div>
            <p v-if="!future" class="text-xs text-destructive">{{ t('social.page.futureTime') }}</p>
        </div>
        <div class="flex items-center justify-between border-t px-2 py-2">
            <Button size="sm" variant="ghost" @click="emit('back')">
                <ArrowLeft data-icon="inline-start" />
                {{ t('social.post.details.back') }}
            </Button>
            <Button :disabled="busy || !future" size="sm" @click="emit('pick', local)">
                {{ t('social.post.details.saveTime') }}
            </Button>
        </div>
    </fieldset>
</template>
