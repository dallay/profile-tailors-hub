<script lang="ts" setup>
import SocialProviderIcon from '@/components/auth/SocialProviderIcon.vue';
import { computed, type Component } from 'vue';
import { useI18n } from 'vue-i18n';
import { cn } from '@/lib/utils';
import { channelDisplayName, type ChannelEvaluation } from '@/modules/social/domain/composer';
import { previewNetwork, type PreviewAuthor } from '@/modules/social/domain/preview';
import GenericPostPreview from '@/modules/social/presentation/components/GenericPostPreview.vue';

// Each network's preview is a file of its own; a new network's file is picked up without changes here.
const previews: Record<string, Component> = Object.fromEntries(
    Object.entries(import.meta.glob<{ default: Component }>('./previews/*Preview.vue', { eager: true })).map(
        ([path, module]) => [previewNetwork(path), module.default],
    ),
);

const props = defineProps<{
    evaluation: ChannelEvaluation;
    author: PreviewAuthor;
    images: string[];
    threadItems?: { body: string; images: string[] }[];
    when?: string;
}>();
const { t } = useI18n();

const name = computed(() => channelDisplayName(props.evaluation.network));
const preview = computed(() => previews[props.evaluation.network] ?? GenericPostPreview);
const textOver = computed(() => {
    if (props.evaluation.threadItems?.length) {
        const worst = props.evaluation.threadItems.reduce(
            (max, item) => Math.max(max, item.status.count - item.status.max),
            0,
        );
        return worst;
    }
    return props.evaluation.status.count - props.evaluation.status.max;
});
const anyTextOver = computed(() =>
    props.evaluation.threadItems?.length
        ? props.evaluation.threadItems.some((item) => item.status.over)
        : props.evaluation.status.over,
);
const anyMediaOver = computed(() =>
    props.evaluation.threadItems?.length
        ? props.evaluation.threadItems.some((item) => item.media.over)
        : props.evaluation.media.over,
);
</script>

<template>
    <section :aria-label="t('social.post.preview.region', { network: name })" class="flex flex-col gap-2">
        <div class="flex items-center justify-between gap-2 text-sm text-muted-foreground">
            <p class="flex items-center gap-1.5">
                <SocialProviderIcon :provider="evaluation.network" class="size-3.5" />
                {{ name }}
                <span v-if="threadItems && threadItems.length > 1" class="text-xs text-muted-foreground">
                    · {{ t('social.composer.thread.count', { count: threadItems.length }, threadItems.length) }}
                </span>
            </p>
            <span
                :class="
                    cn(
                        'text-xs text-muted-foreground tabular-nums',
                        evaluation.status.over && 'font-medium text-destructive',
                    )
                "
            >
                {{ evaluation.status.count }} / {{ evaluation.status.max }}
            </span>
        </div>
        <ul
            v-if="anyTextOver || anyMediaOver"
            class="flex flex-col gap-0.5 text-xs font-medium text-destructive"
            role="status"
        >
            <li v-if="anyTextOver">
                {{ t('social.composer.overLimit', { count: textOver, network: name }, textOver) }}
            </li>
            <li v-if="anyMediaOver">
                {{ t('social.composer.mediaOver', { network: name, max: evaluation.media.max }, evaluation.media.max) }}
            </li>
        </ul>
        <component
            :is="preview"
            :author="author"
            :body="evaluation.body"
            :images="images"
            :network="evaluation.network"
            :thread-items="threadItems"
            :when="when"
        />
    </section>
</template>
