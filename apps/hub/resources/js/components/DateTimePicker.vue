<script lang="ts" setup>
import { CalendarDate, parseDate } from '@internationalized/date';
import { CalendarIcon, X } from '@lucide/vue';
import type { DateValue } from 'reka-ui';
import { computed, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import { Calendar } from '@/components/ui/calendar';
import { Input } from '@/components/ui/input';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { cn } from '@/lib/utils';

/** A wall time as `YYYY-MM-DDTHH:mm`, the same value a datetime-local input holds, or ''. */
const model = defineModel<string>({ required: true });
const props = defineProps<{ id?: string; label: string; disabled?: boolean; defaultTime?: string }>();
const { t, locale: currentLocale } = useI18n();

const open = ref(false);
const day = computed(() => model.value.slice(0, 10));
const time = computed(() => model.value.slice(11, 16) || props.defaultTime || '09:00');
const date = computed<DateValue | undefined>(() => (day.value ? parseDate(day.value) : undefined));
const locale = computed(() => (currentLocale.value === 'es' ? 'es-ES' : 'en-US'));
const summary = computed(() =>
    day.value
        ? new Intl.DateTimeFormat(locale.value, { dateStyle: 'medium', timeZone: 'UTC' }).format(
              date.value!.toDate('UTC'),
          )
        : t('common.dateTimePicker.pickDate'),
);

function pickDay(value: DateValue | undefined) {
    if (!value) return;
    const picked = new CalendarDate(value.year, value.month, value.day).toString();
    model.value = `${picked}T${time.value}`;
    open.value = false;
}

function pickTime(value: string | number) {
    if (!day.value || !value) return;
    model.value = `${day.value}T${String(value).slice(0, 5)}`;
}
</script>

<template>
    <fieldset :aria-label="label" :data-value="model" class="flex min-w-0 flex-wrap items-center gap-2">
        <Popover v-model:open="open">
            <PopoverTrigger as-child>
                <Button
                    :id="id"
                    :class="cn('min-w-44 justify-start font-normal', !day && 'text-muted-foreground')"
                    :disabled="disabled"
                    variant="outline"
                >
                    <CalendarIcon data-icon="inline-start" />
                    {{ summary }}
                </Button>
            </PopoverTrigger>
            <PopoverContent align="start" class="w-auto overflow-hidden p-0">
                <Calendar
                    :locale="locale"
                    :model-value="date"
                    :default-placeholder="date"
                    @update:model-value="pickDay"
                />
            </PopoverContent>
        </Popover>
        <Input
            :aria-label="t('common.dateTimePicker.time')"
            :disabled="disabled || !day"
            :model-value="time"
            class="w-28 appearance-none bg-background [&::-webkit-calendar-picker-indicator]:hidden [&::-webkit-calendar-picker-indicator]:appearance-none"
            step="60"
            type="time"
            @update:model-value="pickTime"
        />
        <Button
            v-if="day"
            :aria-label="t('common.dateTimePicker.clearDate')"
            :disabled="disabled"
            size="icon"
            variant="ghost"
            @click="model = ''"
        >
            <X />
        </Button>
    </fieldset>
</template>
