<script lang="ts" setup>
import { computed, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { Alert, AlertDescription } from '@/components/ui/alert';
import ChannelAvatar from '@/modules/social/presentation/components/ChannelAvatar.vue';
import PublishingImageGrid from '@/modules/social/presentation/components/PublishingImageGrid.vue';
import { usePostLabels } from '@/modules/social/application/usePostLabels';
import type { PublishingPost } from '@/modules/social/domain/posts';
import { foldText } from '@/modules/social/domain/preview';
import { cn } from '@/lib/utils';

const props = defineProps<{
    post: PublishingPost;
    author: { name: string; avatarUrl: string | null };
    mediaBase: string;
    /** The full view folds the text later and shows every image. */
    full?: boolean;
}>();
const { t } = useI18n();
const { errorText } = usePostLabels();

const expanded = ref(false);
watch(
    () => props.post.id,
    () => (expanded.value = false),
);
const fold = computed(() =>
    foldText(props.post.body, props.full ? { characters: 600, lines: 10 } : { characters: 140, lines: 3 }),
);
const text = computed(() => (expanded.value ? props.post.body.trim() : fold.value.text));
const images = computed(() => props.post.media_ids.map((id) => `${props.mediaBase}/${id}`));
</script>

<template>
    <div class="flex gap-3">
        <div class="flex min-w-0 flex-1 flex-col gap-2">
            <div class="flex min-w-0 items-center gap-2">
                <ChannelAvatar :avatar-url="author.avatarUrl" :name="author.name" :network="post.network" size="sm" />
                <p class="truncate text-sm font-semibold">{{ author.name }}</p>
            </div>
            <p
                v-if="text"
                :class="
                    cn(
                        'overflow-y-auto text-sm leading-relaxed break-words whitespace-pre-line',
                        full && 'max-h-[50vh]',
                        !full && 'max-h-64',
                    )
                "
            >
                {{ text }}<template v-if="fold.folded && !expanded">… </template>
                <button
                    v-if="fold.folded"
                    class="font-medium text-muted-foreground hover:text-foreground hover:underline"
                    type="button"
                    @click="expanded = !expanded"
                >
                    {{ expanded ? t('social.post.card.seeLess') : t('social.post.card.seeMore') }}
                </button>
            </p>
            <p v-else class="text-sm text-muted-foreground italic">{{ t('social.post.card.emptyPost') }}</p>
            <PublishingImageGrid v-if="full && images.length" :images="images" class="mt-1" />
            <Alert v-if="post.error" variant="destructive" class="mt-1">
                <AlertDescription>{{ errorText(post.error) }}</AlertDescription>
            </Alert>
        </div>
        <div v-if="!full && images.length" class="relative size-24 shrink-0 overflow-hidden rounded-md border">
            <img :src="images[0]" alt="" class="size-full object-cover" />
            <span
                v-if="images.length > 1"
                class="absolute right-1 bottom-1 rounded bg-background/90 px-1 text-[11px] font-medium tabular-nums"
                >+{{ images.length - 1 }}</span
            >
        </div>
    </div>
</template>
