<script lang="ts" setup>
import { RotateCcw } from '@lucide/vue';
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import ChannelAvatar from '@/modules/social/presentation/components/ChannelAvatar.vue';
import ComposerEditor from '@/modules/social/presentation/components/ComposerEditor.vue';
import ComposerThreadEditor from '@/modules/social/presentation/components/ComposerThreadEditor.vue';
import { channelDisplayName, type ChannelEvaluation, type ThreadDraftItem } from '@/modules/social/domain/composer';
import type { PreviewAuthor } from '@/modules/social/domain/preview';

const props = defineProps<{
    evaluation: ChannelEvaluation;
    author: PreviewAuthor;
    editable: boolean;
    csrf: string;
    mediaBase: string;
    unsplash?: string;
    invalidate: (path: string) => void;
    /** Images are still uploading into this post, so it cannot drop its own copy yet. */
    uploading?: boolean;
}>();
const emit = defineEmits<{
    body: [value: string];
    media: [ids: string[]];
    threadItems: [items: ThreadDraftItem[]];
    reset: [];
}>();
const { t } = useI18n();

const name = computed(() => channelDisplayName(props.evaluation.network));
const body = computed({ get: () => props.evaluation.body, set: (value: string) => emit('body', value) });
const mediaIds = computed({ get: () => props.evaluation.mediaIds, set: (ids: string[]) => emit('media', ids) });
</script>

<template>
    <section :aria-labelledby="`channel-editor-${evaluation.network}`" class="flex flex-col gap-2">
        <header class="flex items-center gap-2">
            <ChannelAvatar :avatar-url="author.avatarUrl" :name="author.name" :network="evaluation.network" size="sm" />
            <h3 :id="`channel-editor-${evaluation.network}`" class="min-w-0 truncate text-sm font-medium">
                {{ t('social.composer.channelPost', { network: name }) }}
            </h3>
            <Badge v-if="evaluation.customized" variant="secondary">{{ t('social.composer.customized') }}</Badge>
            <Button
                v-if="evaluation.customized && editable"
                :disabled="uploading"
                class="ml-auto text-muted-foreground"
                size="xs"
                variant="ghost"
                @click="emit('reset')"
            >
                <RotateCcw data-icon="inline-start" />
                {{ t('social.composer.resetChannel') }}
            </Button>
        </header>
        <ComposerThreadEditor
            v-if="evaluation.network === 'threads'"
            :author="author"
            :count-id="`post-text-count-${evaluation.network}`"
            :csrf="csrf"
            :editable="editable"
            :evaluation="evaluation"
            :invalidate="invalidate"
            :media-base="mediaBase"
            :unsplash="unsplash"
            @update:items="(items) => emit('threadItems', items)"
        />
        <ComposerEditor
            v-else
            v-model:media-ids="mediaIds"
            v-model:text="body"
            :count-id="`post-text-count-${evaluation.network}`"
            :csrf="csrf"
            :editable="editable"
            :invalidate="invalidate"
            :label="t('social.composer.channelPostText', { network: name })"
            :max-media="evaluation.media.max"
            :media="evaluation.media"
            :media-base="mediaBase"
            :network="evaluation.network"
            :status="evaluation.status"
            :unsplash="unsplash"
            class="min-h-56"
        />
    </section>
</template>
