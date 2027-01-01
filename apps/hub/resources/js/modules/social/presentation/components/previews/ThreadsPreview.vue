<script lang="ts" setup>
import { Ellipsis, Heart, MessageCircle, Repeat2, Send } from '@lucide/vue';
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
import PublishingImageGrid from '@/modules/social/presentation/components/PublishingImageGrid.vue';
import { initials, type PostPreviewProps, type PreviewThreadItem } from '@/modules/social/domain/preview';

const props = defineProps<PostPreviewProps>();
const { t } = useI18n();

const items = computed<PreviewThreadItem[]>(() =>
    props.threadItems && props.threadItems.length > 0
        ? props.threadItems
        : [{ body: props.body, images: props.images }],
);
</script>

<template>
    <article
        class="flex w-full flex-col rounded-lg border bg-card px-4 py-3 font-[system-ui] text-card-foreground shadow-xs"
    >
        <div v-for="(item, index) in items" :key="index" class="flex w-full gap-3">
            <div class="flex flex-col items-center">
                <Avatar class="size-9 shrink-0">
                    <AvatarImage v-if="author.avatarUrl" :src="author.avatarUrl" alt="" />
                    <AvatarFallback class="text-xs font-semibold">{{ initials(author.name) }}</AvatarFallback>
                </Avatar>
                <div
                    v-if="index < items.length - 1"
                    aria-hidden="true"
                    class="my-1.5 w-0.5 flex-1 rounded-full bg-border"
                />
            </div>
            <div :class="['flex min-w-0 flex-1 flex-col gap-1', index < items.length - 1 && 'pb-3']">
                <p class="flex items-center gap-2 text-[0.9375rem] leading-5">
                    <span class="truncate font-semibold">{{ author.handle }}</span>
                    <span class="shrink-0 text-muted-foreground">
                        {{
                            index === 0
                                ? when || t('social.post.preview.nowThreads')
                                : t('social.post.preview.nowThreads')
                        }}
                    </span>
                    <span v-if="items.length > 1" class="text-xs text-muted-foreground tabular-nums">
                        {{ index + 1 }}/{{ items.length }}
                    </span>
                    <Ellipsis aria-hidden="true" class="ml-auto size-4 shrink-0 text-muted-foreground" />
                </p>
                <!-- Threads shows the whole post: its 500-character limit keeps it short. -->
                <p v-if="item.body.trim()" class="text-[0.9375rem] leading-5 break-words whitespace-pre-wrap">
                    {{ item.body.trim() }}
                </p>
                <p v-else class="text-[0.9375rem] text-muted-foreground italic">
                    {{ t('social.post.preview.placeholder') }}
                </p>
                <PublishingImageGrid v-if="item.images.length" :images="item.images" carousel class="mt-1" />
                <div aria-hidden="true" class="-ml-2 flex gap-1 pt-1 text-foreground/80">
                    <span v-for="icon in [Heart, MessageCircle, Repeat2, Send]" :key="icon.name" class="p-2">
                        <component :is="icon" class="size-[1.125rem]" />
                    </span>
                </div>
            </div>
        </div>
    </article>
</template>
