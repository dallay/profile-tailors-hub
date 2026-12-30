<script lang="ts" setup>
import { CalendarDate, parseDate, today } from '@internationalized/date';
import { ArrowLeft, CalendarDays, Check, ChevronDown, Clock, ListPlus, Send } from '@lucide/vue';
import type { DateValue } from 'reka-ui';
import { computed, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import { Calendar } from '@/components/ui/calendar';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import type { ScheduleMode } from '@/features/social/domain/composer';
import { cn } from '@/lib/utils';

/** When the post goes out: now, in the next free slot, or at a wall time `YYYY-MM-DDTHH:mm` in `zone`. */
const mode = defineModel<ScheduleMode>('mode', { required: true });
const local = defineModel<string>('local', { required: true });
const props = defineProps<{ zone: string }>();

const { t, locale } = useI18n();
const open = ref(false);
/** The panel shows the calendar, or the list of other ways to send the post. */
const panel = ref<'date' | 'actions'>('date');
watch(open, (value) => value && (panel.value = mode.value === 'custom' ? 'date' : 'actions'));

const modes = computed(() => [
    { value: 'now' as const, label: t('social.composer.schedule.now'), icon: Send },
    { value: 'next' as const, label: t('social.composer.schedule.next'), icon: ListPlus },
    { value: 'custom' as const, label: t('social.composer.schedule.custom'), icon: CalendarDays },
]);
const current = computed(() => modes.value.find((item) => item.value === mode.value) ?? modes.value[2]);

const day = computed(() => local.value.slice(0, 10));
const time = computed(() => local.value.slice(11, 16) || '09:00');
const date = computed<DateValue | undefined>(() => (day.value ? parseDate(day.value) : undefined));
const firstDay = computed(() => today(props.zone));

const summary = computed(() => {
    if (mode.value !== 'custom') return current.value.label;
    if (!date.value) return t('social.composer.schedule.custom');
    const [hour, minute] = time.value.split(':').map(Number);
    const at = new Date(Date.UTC(date.value.year, date.value.month - 1, date.value.day, hour, minute));
    return new Intl.DateTimeFormat(locale.value, {
        month: 'short',
        day: 'numeric',
        hour: 'numeric',
        minute: '2-digit',
        timeZone: 'UTC',
    }).format(at);
});

function pickDay(value: DateValue | undefined) {
    if (!value) return;
    local.value = `${new CalendarDate(value.year, value.month, value.day).toString()}T${time.value}`;
}

function pickTime(event: Event) {
    const value = (event.target as HTMLInputElement).value;
    if (!value) return;
    local.value = `${day.value || firstDay.value.toString()}T${value.slice(0, 5)}`;
}

function choose(next: ScheduleMode) {
    mode.value = next;
    if (next === 'custom') panel.value = 'date';
    else open.value = false;
}
</script>

<template>
    <div
        :aria-label="mode === 'custom' ? t('social.composer.scheduleFor') : undefined"
        :data-value="mode === 'custom' ? local : undefined"
        :role="mode === 'custom' ? 'group' : undefined"
        class="flex min-w-0 max-sm:flex-1"
    >
        <Popover v-model:open="open">
            <PopoverTrigger as-child>
                <Button
                    :aria-label="t('social.composer.schedule.trigger', { mode: summary })"
                    class="min-w-0 justify-between font-normal max-sm:flex-1"
                    data-testid="composer-when"
                    variant="outline"
                >
                    <component :is="current.icon" data-icon="inline-start" />
                    <span class="truncate">{{ summary }}</span>
                    <ChevronDown data-icon="inline-end" />
                </Button>
            </PopoverTrigger>
            <PopoverContent align="end" class="w-80 p-0" side="top">
                <div v-if="panel === 'date'" class="flex flex-col">
                    <Calendar
                        :default-placeholder="date ?? firstDay"
                        :locale="locale"
                        :min-value="firstDay"
                        :model-value="date"
                        class="mx-auto"
                        @update:model-value="pickDay"
                    />
                    <div class="flex flex-col gap-1.5 border-t px-4 py-3">
                        <label class="text-xs font-medium text-muted-foreground" for="composer-when-time">{{
                            t('social.composer.schedule.time')
                        }}</label>
                        <div
                            class="flex h-9 items-center gap-2 rounded-md border bg-background px-3 shadow-xs focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50"
                        >
                            <Clock aria-hidden="true" class="size-4 text-muted-foreground" />
                            <input
                                id="composer-when-time"
                                :disabled="!day"
                                :value="time"
                                class="min-w-0 flex-1 bg-transparent text-sm tabular-nums outline-none disabled:opacity-50 [&::-webkit-calendar-picker-indicator]:hidden"
                                step="60"
                                type="time"
                                @change="pickTime"
                                @input="pickTime"
                            />
                            <span class="truncate text-xs text-muted-foreground">{{ zone }}</span>
                        </div>
                    </div>
                    <div class="flex items-center justify-between border-t px-2 py-2">
                        <Button size="sm" variant="ghost" @click="panel = 'actions'">
                            <ArrowLeft data-icon="inline-start" />
                            {{ t('social.composer.schedule.more') }}
                        </Button>
                        <Button :disabled="!day" size="sm" variant="ghost" @click="open = false">
                            <Check data-icon="inline-start" />
                            {{ t('social.composer.schedule.done') }}
                        </Button>
                    </div>
                </div>
                <div
                    v-else
                    :aria-label="t('social.composer.schedule.more')"
                    class="flex flex-col gap-1 p-2"
                    role="menu"
                >
                    <button
                        v-for="item in modes"
                        :key="item.value"
                        :aria-checked="mode === item.value"
                        :class="
                            cn(
                                'flex items-center gap-2 rounded-md px-3 py-2 text-left text-sm hover:bg-muted focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none',
                                mode === item.value && 'bg-muted font-medium',
                            )
                        "
                        role="menuitemradio"
                        type="button"
                        @click="choose(item.value)"
                    >
                        <component :is="item.icon" aria-hidden="true" class="size-4 text-muted-foreground" />
                        <span class="flex-1">{{ item.label }}</span>
                        <Check v-if="mode === item.value" aria-hidden="true" class="size-4" />
                    </button>
                </div>
            </PopoverContent>
        </Popover>
    </div>
</template>
