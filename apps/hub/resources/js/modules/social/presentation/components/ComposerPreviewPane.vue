<script lang="ts" setup>
import { useI18n } from 'vue-i18n';
import PostPreview from '@/modules/social/presentation/components/PostPreview.vue';
import { channelDisplayName, type ChannelEvaluation } from '@/modules/social/domain/composer';
import type { PreviewAuthor } from '@/modules/social/domain/preview';
import { cn } from '@/lib/utils';

defineProps<{
    evaluations: ChannelEvaluation[];
    /** The profile each channel's post goes out as. */
    authorFor: (evaluation: ChannelEvaluation) => PreviewAuthor;
    mediaBase: string;
    when?: string;
    /** On small screens only one pane shows at a time; wide screens show both. */
    active: boolean;
}>();

const { t } = useI18n();
</script>

<template>
    <div :class="cn('flex min-h-0 min-w-0 flex-col bg-muted/30 lg:border-l', !active && 'hidden lg:flex')">
        <div class="flex flex-1 flex-col gap-5 p-5 lg:overflow-y-auto">
            <div class="flex flex-col gap-1">
                <h3 class="text-base font-semibold">
                    {{
                        evaluations.length === 1
                            ? t('social.post.preview.networkHeading', {
                                  network: channelDisplayName(evaluations[0].network),
                              })
                            : t('social.post.preview.heading')
                    }}
                </h3>
                <p class="text-xs text-muted-foreground">{{ t('social.post.preview.info') }}</p>
            </div>
            <PostPreview
                v-for="evaluation in evaluations"
                :key="evaluation.network"
                :author="authorFor(evaluation)"
                :evaluation="evaluation"
                :images="evaluation.mediaIds.map((id) => `${mediaBase}/${id}`)"
                :thread-items="
                    evaluation.threadItems?.map((item) => ({
                        body: item.body,
                        images: item.mediaIds.map((id) => `${mediaBase}/${id}`),
                    }))
                "
                :when="when"
            />
            <div
                v-if="!evaluations.length"
                class="flex flex-1 flex-col items-center justify-center gap-3 text-center text-sm text-muted-foreground"
            >
                <div aria-hidden="true" class="flex h-28 w-24 flex-col gap-1.5 rounded-lg border bg-card p-2">
                    <div class="flex items-center gap-1.5">
                        <span class="size-3 rounded-full bg-muted" />
                        <span class="h-1.5 flex-1 rounded bg-muted" />
                    </div>
                    <span class="h-1.5 w-3/4 rounded bg-muted" />
                    <span class="mt-1 flex-1 rounded bg-muted" />
                </div>
                {{ t('social.post.preview.empty') }}
            </div>
        </div>
    </div>
</template>
