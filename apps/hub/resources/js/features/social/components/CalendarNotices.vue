<script lang="ts" setup>
import { useI18n } from 'vue-i18n';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import type { PartialDay } from '@/features/social/composables/useCalendarPosts';
import { formatCalendarDate } from '@/features/social/domain/calendar';
import { channelDisplayName, type PublishingChannelKey } from '@/features/social/domain/composer';

defineProps<{
    loading: boolean;
    empty: boolean;
    /** Days the week view could not list in full; empty hides the notice. */
    partialDays: PartialDay[];
    /** Drafts with no time, which the calendar cannot place. */
    undated: number;
    /** Networks to offer when no channel is connected; empty means the calendar is open. */
    connectable: PublishingChannelKey[];
    locked: boolean;
}>();

const emit = defineEmits<{ openAll: []; openDrafts: []; connect: [network: PublishingChannelKey] }>();
const { t, locale } = useI18n();
</script>

<template>
    <Alert v-if="locked" class="mb-2">
        <AlertDescription class="flex flex-wrap items-center gap-x-3 gap-y-2">
            <span>{{ t('social.calendar.locked') }}</span>
            <Button
                v-for="network in connectable"
                :key="network"
                size="sm"
                variant="outline"
                @click="emit('connect', network)"
            >
                {{ t('social.channels.connectNetwork', { network: channelDisplayName(network) }) }}
            </Button>
        </AlertDescription>
    </Alert>
    <output v-if="loading" class="block mb-2 text-sm text-muted-foreground">
        {{ t('social.calendar.loading') }}
    </output>
    <output v-else-if="empty" class="block mb-2 text-sm text-muted-foreground">
        {{ t('social.calendar.empty') }}
    </output>
    <p v-if="undated" class="mb-2 text-sm text-muted-foreground">
        {{ t('social.calendar.undated.count', { count: undated }, undated) }}
        <Button class="h-auto p-0" size="sm" variant="link" @click="emit('openDrafts')"
            >{{ t('social.calendar.undated.open') }}
        </Button>
    </p>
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
