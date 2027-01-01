<script lang="ts" setup>
import { Ellipsis, Globe, MessageSquareText, Repeat2, Send, ThumbsUp } from '@lucide/vue';
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
import PublishingImageGrid from '@/modules/social/presentation/components/PublishingImageGrid.vue';
import { foldText, initials, type PostPreviewProps } from '@/modules/social/domain/preview';

const props = defineProps<PostPreviewProps>();
const { t } = useI18n();

// The LinkedIn feed shows about three lines before "…more".
const shown = computed(() => foldText(props.body, { characters: 210, lines: 3 }));
const actions = computed(() => [
    { icon: ThumbsUp, label: t('social.post.preview.like') },
    { icon: MessageSquareText, label: t('social.post.preview.comment') },
    { icon: Repeat2, label: t('social.post.preview.repost') },
    { icon: Send, label: t('social.post.preview.send') },
]);
</script>

<template>
    <article
        class="@container w-full overflow-hidden rounded-lg border bg-card font-[system-ui] text-card-foreground shadow-xs"
    >
        <header class="flex items-start gap-2 px-4 pt-3">
            <Avatar class="size-12 shrink-0">
                <AvatarImage v-if="author.avatarUrl" :src="author.avatarUrl" alt="" />
                <AvatarFallback class="text-sm font-semibold">{{ initials(author.name) }}</AvatarFallback>
            </Avatar>
            <div class="min-w-0 flex-1 leading-tight">
                <p class="truncate text-sm font-semibold">{{ author.name }}</p>
                <p class="mt-0.5 flex items-center gap-1 text-xs text-muted-foreground">
                    <span class="truncate">{{ when || t('social.post.preview.nowLinkedin') }}</span>
                    <span aria-hidden="true">•</span>
                    <Globe aria-hidden="true" class="size-3 shrink-0" />
                </p>
            </div>
            <Ellipsis aria-hidden="true" class="size-5 shrink-0 text-muted-foreground" />
        </header>
        <div class="px-4 pt-2 pb-3 text-sm leading-5 break-words whitespace-pre-wrap">
            <template v-if="shown.text"
                >{{ shown.text
                }}<span v-if="shown.folded" class="text-muted-foreground">…{{ t('social.post.preview.more') }}</span>
            </template>
            <span v-else class="text-muted-foreground italic">{{ t('social.post.preview.placeholder') }}</span>
        </div>
        <PublishingImageGrid v-if="images.length" :images="images" flush />
        <footer
            aria-hidden="true"
            class="mx-4 flex justify-between border-t py-1 text-xs font-semibold text-muted-foreground"
        >
            <span v-for="action in actions" :key="action.label" class="inline-flex items-center gap-1.5 px-2 py-2.5">
                <component :is="action.icon" class="size-4" />
                <!-- On a narrow card LinkedIn shows the icons alone, as its phone app does. -->
                <span class="@max-[21rem]:hidden">{{ action.label }}</span>
            </span>
        </footer>
    </article>
</template>
