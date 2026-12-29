<script lang="ts" setup>
import { useI18n } from 'vue-i18n';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    ALL_CHANNELS,
    channelDisplayName,
    type ChannelMap,
    type PublishingNetworkFilter,
} from '@/features/social/domain/composer';
import { cn } from '@/lib/utils';

defineProps<{
    title: string;
    workspaceName: string;
    network: PublishingNetworkFilter;
    networkName: string;
    channels: ChannelMap;
    connected: boolean;
    driver: string;
    busy: boolean;
}>();

const emit = defineEmits<{ connect: []; disconnect: [] }>();
const { t } = useI18n();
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
                    :class="cn('size-1.5 rounded-full bg-muted-foreground/50', connected && 'bg-chart-2')"
                    aria-hidden="true"
                />
                <span>{{
                    driver === 'simulated'
                        ? t('social.page.driver.simulated')
                        : driver === 'disabled'
                          ? t('social.page.driver.disabled')
                          : t('social.page.driver.public')
                }}</span>
            </p>
        </div>
        <div v-if="network === 'all'" class="flex flex-wrap items-center gap-2">
            <Badge v-for="ch in ALL_CHANNELS" :key="ch" :variant="channels[ch].connected ? 'secondary' : 'outline'">
                {{ channelDisplayName(ch) }} ·
                {{ channels[ch].connected ? t('social.page.connected') : t('social.page.notConnected') }}
            </Badge>
        </div>
        <Button
            v-else-if="driver !== 'disabled'"
            :disabled="busy"
            variant="outline"
            @click="connected ? emit('disconnect') : emit('connect')"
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
