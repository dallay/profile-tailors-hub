<script lang="ts" setup>
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    channelDisplayName,
    connectableNetworks,
    connectedNetworks,
    type ChannelMap,
    type PublishingChannelKey,
    type PublishingNetworkFilter,
} from '@/features/social/domain/composer';
import { cn } from '@/lib/utils';

const props = defineProps<{
    title: string;
    workspaceName: string;
    network: PublishingNetworkFilter;
    networkName: string;
    channels: ChannelMap;
    connected: boolean;
    driver: string;
    busy: boolean;
}>();

const emit = defineEmits<{ connect: [network: PublishingChannelKey]; disconnect: [] }>();
const { t } = useI18n();
const connectedList = computed(() => connectedNetworks(props.channels));
const connectableList = computed(() => connectableNetworks(props.channels));
const statusActive = computed(() => (props.network === 'all' ? connectedList.value.length > 0 : props.connected));
const statusSummary = computed(() => {
    if (props.network === 'all') {
        return t('social.channelSettings.connected', { count: connectedList.value.length }, connectedList.value.length);
    }
    if (props.driver === 'simulated') return t('social.page.driver.simulated');
    if (props.driver === 'disabled') return t('social.page.driver.disabled');
    return t('social.page.driver.public');
});
</script>

<template>
    <section class="flex flex-wrap items-start justify-between gap-4">
        <div class="min-w-0">
            <h1 class="text-2xl font-semibold tracking-tight">
                {{ title }}
            </h1>
            <p class="mt-1 flex items-center gap-2 text-sm text-muted-foreground">
                <span>{{ workspaceName }}</span>
                <span aria-hidden="true">·</span>
                <span
                    :class="cn('size-1.5 rounded-full bg-muted-foreground/50', statusActive && 'bg-chart-2')"
                    aria-hidden="true"
                />
                <span>{{ statusSummary }}</span>
            </p>
        </div>
        <div v-if="network === 'all'" class="flex flex-wrap items-center gap-2">
            <template v-if="connectedList.length">
                <Badge v-for="ch in connectedList" :key="ch" variant="secondary">
                    {{ channelDisplayName(ch) }} · {{ t('social.page.connected') }}
                </Badge>
            </template>
            <template v-else>
                <Button
                    v-for="ch in connectableList"
                    :key="ch"
                    :disabled="busy"
                    variant="outline"
                    @click="emit('connect', ch)"
                >
                    {{ t('social.page.connectNetwork', { network: channelDisplayName(ch) }) }}
                </Button>
            </template>
        </div>
        <Button
            v-else-if="driver !== 'disabled'"
            :disabled="busy"
            variant="outline"
            @click="connected ? emit('disconnect') : emit('connect', network)"
            >{{
                connected
                    ? t('social.page.disconnect')
                    : driver === 'simulated'
                      ? t('social.page.connectSimulator')
                      : t('social.page.connectNetwork', { network: networkName })
            }}
        </Button>
    </section>
</template>
