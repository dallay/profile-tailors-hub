<script lang="ts" setup>
import { useI18n } from 'vue-i18n';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
import PublishingImageGrid from '@/modules/social/presentation/components/PublishingImageGrid.vue';
import { initials, type PostPreviewProps } from '@/modules/social/domain/preview';

/** The preview of a network that has no preview of its own yet: the text and images, plainly. */
defineProps<PostPreviewProps>();
const { t } = useI18n();
</script>

<template>
    <article class="flex w-full flex-col gap-3 rounded-lg border bg-card p-4 text-card-foreground shadow-xs">
        <header class="flex items-center gap-2">
            <Avatar class="size-10 shrink-0">
                <AvatarImage v-if="author.avatarUrl" :src="author.avatarUrl" alt="" />
                <AvatarFallback class="text-xs font-semibold">{{ initials(author.name) }}</AvatarFallback>
            </Avatar>
            <div class="min-w-0">
                <p class="truncate text-sm font-semibold">{{ author.name }}</p>
                <p class="text-xs text-muted-foreground">{{ when || t('social.post.preview.nowLinkedin') }}</p>
            </div>
        </header>
        <p v-if="body.trim()" class="text-sm break-words whitespace-pre-wrap">{{ body.trim() }}</p>
        <p v-else class="text-sm text-muted-foreground italic">{{ t('social.post.preview.placeholder') }}</p>
        <PublishingImageGrid v-if="images.length" :images="images" />
    </article>
</template>
