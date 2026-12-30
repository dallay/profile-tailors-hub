<script lang="ts" setup>
import { Link2 } from '@lucide/vue';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from '@/components/ui/empty';
import { channelDisplayName, type PublishingChannelKey } from '@/features/social/domain/composer';

defineProps<{ connectable: PublishingChannelKey[]; busy?: boolean }>();
const emit = defineEmits<{ connect: [network: PublishingChannelKey] }>();
const { t } = useI18n();
</script>

<template>
    <Empty class="flex-1 border">
        <EmptyHeader>
            <EmptyTitle as="h3">{{ t('social.composer.noChannels.title') }}</EmptyTitle>
            <EmptyDescription>{{ t('social.composer.noChannels.description') }}</EmptyDescription>
        </EmptyHeader>
        <div class="flex flex-wrap justify-center gap-2">
            <Button
                v-for="network in connectable"
                :key="network"
                :disabled="busy"
                variant="outline"
                @click="emit('connect', network)"
            >
                <Link2 data-icon="inline-start" />
                {{ t('social.channels.connectNetwork', { network: channelDisplayName(network) }) }}
            </Button>
        </div>
    </Empty>
</template>
