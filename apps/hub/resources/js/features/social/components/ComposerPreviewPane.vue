<script lang="ts" setup>
import { useI18n } from 'vue-i18n';
import PublishingPostPreview from '@/features/social/components/PublishingPostPreview.vue';
import type { ChannelEvaluation } from '@/features/social/domain/composer';
import { cn } from '@/lib/utils';

defineProps<{
    evaluations: ChannelEvaluation[];
    author: string;
    images: string[];
    when?: string;
    /** On small screens only one pane shows at a time; wide screens show both. */
    active: boolean;
}>();

const { t } = useI18n();
</script>

<template>
    <div :class="cn('flex min-h-0 min-w-0 flex-col bg-muted/30 lg:border-l', !active && 'hidden lg:flex')">
        <div class="flex flex-1 flex-col gap-6 p-5 lg:overflow-y-auto">
            <PublishingPostPreview
                v-for="evaluation in evaluations"
                :key="evaluation.network"
                :author="author"
                :body="evaluation.body"
                :images="images"
                :network="evaluation.network"
                :when="when"
            />
            <p v-if="!evaluations.length" class="text-sm text-muted-foreground">
                {{ t('social.composer.selectPreview') }}
            </p>
        </div>
    </div>
</template>
