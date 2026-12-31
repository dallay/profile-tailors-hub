<script lang="ts" setup>
import { Check, ExternalLink, Lightbulb } from '@lucide/vue';
import { computed, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import { hostOf, timeAgo, type FeedItem } from '@/features/ideas/domain/feeds';

const props = defineProps<{ item: FeedItem; now: number; busy: boolean; saved: boolean }>();
const emit = defineEmits<{ save: [] }>();
const { t, locale } = useI18n();
const imageFailed = ref(false);
const published = computed(() => timeAgo(props.item.publishedAt, props.now, locale.value));
const source = computed(() => hostOf(props.item.url) ?? props.item.feedTitle);
</script>

<template>
    <article class="flex h-full flex-col overflow-hidden rounded-lg border bg-card shadow-xs">
        <img
            v-if="item.imageUrl && !imageFailed"
            :src="item.imageUrl"
            alt=""
            class="aspect-video w-full bg-muted object-cover"
            decoding="async"
            loading="lazy"
            referrerpolicy="no-referrer"
            @error="imageFailed = true"
        />
        <div class="flex flex-1 flex-col gap-2 p-4">
            <p class="truncate text-xs text-muted-foreground">
                {{ item.feedTitle }} ·
                <time :datetime="new Date(item.publishedAt * 1000).toISOString()">{{ published }}</time>
            </p>
            <h3 class="text-sm leading-snug font-medium break-words">
                <a
                    v-if="item.url"
                    :href="item.url"
                    class="hover:underline focus-visible:underline"
                    rel="noopener noreferrer"
                    target="_blank"
                >
                    {{ item.title }}<span class="sr-only"> {{ t('ideas.feeds.opensInNewTab') }}</span>
                </a>
                <template v-else>{{ item.title }}</template>
            </h3>
            <p v-if="item.summary" class="line-clamp-3 text-sm break-words text-muted-foreground">{{ item.summary }}</p>
            <footer class="mt-auto flex items-center justify-between gap-2 pt-1">
                <span class="inline-flex min-w-0 items-center gap-1 truncate text-xs text-muted-foreground">
                    <ExternalLink v-if="item.url" aria-hidden="true" class="size-3 shrink-0" />{{ source }}
                </span>
                <Button
                    :aria-label="saved ? undefined : t('ideas.feeds.saveNamed', { title: item.title })"
                    :disabled="busy || saved"
                    size="sm"
                    variant="outline"
                    @click="emit('save')"
                >
                    <Check v-if="saved" data-icon="inline-start" />
                    <Lightbulb v-else data-icon="inline-start" />
                    {{ saved ? t('ideas.feeds.saved') : t('ideas.feeds.save') }}
                </Button>
            </footer>
        </div>
    </article>
</template>
