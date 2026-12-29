<script lang="ts" setup>
import { useI18n } from 'vue-i18n';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import type { CopyTab } from '@/features/social/composables/usePostComposer';
import {
    channelDisplayName,
    type ChannelEvaluation,
    type PublishingChannelKey,
} from '@/features/social/domain/composer';

defineProps<{
    evaluations: ChannelEvaluation[];
    /** Whether the open channel tab has copy of its own. */
    customized: boolean;
}>();

const activeTab = defineModel<CopyTab>({ required: true });
const emit = defineEmits<{ customize: [network: PublishingChannelKey, enabled: boolean] }>();
const { t } = useI18n();
</script>

<template>
    <div class="flex flex-wrap items-center justify-between gap-2">
        <ToggleGroup
            :aria-label="t('social.composer.copyPerChannel')"
            :model-value="activeTab"
            size="sm"
            type="single"
            variant="outline"
            @update:model-value="(tab) => tab && (activeTab = tab as CopyTab)"
        >
            <ToggleGroupItem value="shared">{{ t('social.composer.shared') }}</ToggleGroupItem>
            <ToggleGroupItem v-for="evaluation in evaluations" :key="evaluation.network" :value="evaluation.network">
                {{ channelDisplayName(evaluation.network) }}
                <Badge v-if="evaluation.status.over" variant="destructive"
                    >{{ evaluation.status.count }}/{{ evaluation.status.max }}</Badge
                >
                <Badge v-else-if="evaluation.customized" variant="secondary">{{ t('social.composer.custom') }}</Badge>
            </ToggleGroupItem>
        </ToggleGroup>
        <Button
            v-if="activeTab !== 'shared'"
            size="xs"
            type="button"
            variant="ghost"
            @click="emit('customize', activeTab, !customized)"
        >
            {{ customized ? t('social.composer.useShared') : t('social.composer.customize') }}
        </Button>
    </div>
</template>
