<script lang="ts" setup>
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import type { PartialDay } from '@/features/social/composables/useCalendarPosts';
import { formatCalendarDate } from '@/features/social/domain/calendar';

defineProps<{
    loading: boolean;
    empty: boolean;
    /** Days the week view could not list in full; empty hides the notice. */
    partialDays: PartialDay[];
}>();

const emit = defineEmits<{ openAll: [] }>();
const { t, locale } = useI18n();
</script>

<template>
    <output v-if="loading" class="block mb-2 text-sm text-muted-foreground">
        {{ t('social.calendar.loading') }}
    </output>
    <output v-else-if="empty" class="block mb-2 text-sm text-muted-foreground">
        {{ t('social.calendar.empty') }}
    </output>
    <ul
        v-if="partialDays.length"
        :aria-label="t('social.calendar.partialLabel')"
        class="mb-2 grid gap-1 text-sm text-muted-foreground"
    >
        <li v-for="day in partialDays" :key="day.date.toString()">
            {{
                t('social.calendar.partialDay', {
                    day: formatCalendarDate(day.date, locale, { dateStyle: 'full' }),
                    shown: day.shown,
                    total: day.total,
                })
            }}
        </li>
        <li>
            <Button class="h-auto p-0" size="sm" variant="link" @click="emit('openAll')"
                >{{ t('social.calendar.openAll') }}
            </Button>
        </li>
    </ul>
</template>
