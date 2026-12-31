<script lang="ts" setup>
import { CalendarDays, LayoutList } from '@lucide/vue';
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { calendarModes } from '@/features/social/composables/usePublishingView';
import { usePostLabels } from '@/features/social/composables/usePostLabels';
import {
    channelDisplayName,
    type PublishingChannelKey,
    type PublishingNetworkFilter,
} from '@/features/social/domain/composer';
import type { PublishingView } from '@/lib/application-navigation';
import SegmentedControl from '@/shared/components/SegmentedControl.vue';

const props = defineProps<{
    network: PublishingNetworkFilter;
    /** The networks the reader has connected; only these can be filtered on. */
    networks: PublishingChannelKey[];
    view: PublishingView;
    showCalendarModes: boolean;
    zones: string[];
}>();

const zone = defineModel<string>('zone', { required: true });
const emit = defineEmits<{ network: [next: PublishingNetworkFilter]; view: [next: PublishingView] }>();
const { t } = useI18n();
const { stateLabel } = usePostLabels();
const calendarModeIcons = { list: LayoutList, week: CalendarDays, month: CalendarDays } as const;
const networkOptions = computed(() => {
    // A link may name a network the reader has not connected; it stays listed while selected.
    const shown =
        props.network === 'all' || props.networks.includes(props.network)
            ? props.networks
            : [...props.networks, props.network];
    return [
        { value: 'all' as PublishingNetworkFilter, label: t('social.page.allChannels') },
        ...shown.map((network) => ({ value: network as PublishingNetworkFilter, label: channelDisplayName(network) })),
    ];
});
const modeOptions = computed(() =>
    calendarModes.map((mode) => ({ value: mode, label: stateLabel(mode), icon: calendarModeIcons[mode] })),
);
</script>

<template>
    <div class="flex flex-wrap items-center gap-2 pb-3 sm:ml-auto sm:justify-end">
        <SegmentedControl
            v-if="networks.length || network !== 'all'"
            :label="t('social.page.channelFilter')"
            :model-value="network"
            :options="networkOptions"
            class="inline-flex rounded-lg border bg-background p-0.5"
            @update:model-value="emit('network', $event)"
        />
        <SegmentedControl
            v-if="showCalendarModes"
            :label="t('social.page.calendarView')"
            :model-value="view"
            :options="modeOptions"
            class="inline-flex rounded-lg border bg-background p-0.5"
            @update:model-value="emit('view', $event)"
        />
        <NativeSelect v-model="zone" :aria-label="t('social.page.timeZone')" class="max-w-56" size="sm">
            <NativeSelectOption v-for="item in zones" :key="item" :value="item">{{ item }}</NativeSelectOption>
        </NativeSelect>
    </div>
</template>
