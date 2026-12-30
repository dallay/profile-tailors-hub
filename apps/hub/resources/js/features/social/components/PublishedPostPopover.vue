<script lang="ts" setup>
import { CircleCheck, ExternalLink, Maximize2 } from '@lucide/vue';
import { computed, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import { Popover, PopoverAnchor, PopoverContent } from '@/components/ui/popover';
import ChannelAvatar from '@/features/social/components/ChannelAvatar.vue';
import { ownAccount, type ChannelAccount } from '@/features/social/domain/account-shares';
import { livePostUrl, type PublishingPost } from '@/features/social/domain/posts';
import { foldText } from '@/features/social/domain/preview';

const props = defineProps<{
    /** The published post on show, and the calendar entry it opens beside. */
    post: PublishingPost | null;
    anchor: HTMLElement | null;
    accounts: ChannelAccount[];
    mediaBase: string;
    zone: string;
}>();
const emit = defineEmits<{ close: []; details: [post: PublishingPost] }>();
const { t, locale } = useI18n();

const expanded = ref(false);
watch(
    () => props.post?.id,
    () => (expanded.value = false),
);

const author = computed(() => {
    const post = props.post;
    if (!post) return { name: '', avatarUrl: null };
    const account = post.mine ? ownAccount(props.accounts, post.network) : undefined;
    return { name: account?.displayName || post.author, avatarUrl: account?.avatarUrl ?? null };
});
const when = computed(() =>
    props.post?.due_at
        ? new Intl.DateTimeFormat(locale.value, {
              month: 'short',
              day: 'numeric',
              hour: 'numeric',
              minute: '2-digit',
              timeZone: props.zone,
          }).format(props.post.due_at * 1000)
        : '',
);
const fold = computed(() => foldText(props.post?.body ?? '', { characters: 140, lines: 3 }));
const text = computed(() => (expanded.value ? (props.post?.body.trim() ?? '') : fold.value.text));
const images = computed(() => props.post?.media_ids.map((id) => `${props.mediaBase}/${id}`) ?? []);
const liveUrl = computed(() => (props.post ? livePostUrl(props.post) : null));
</script>

<template>
    <Popover :open="Boolean(post && anchor)" @update:open="(open) => !open && emit('close')">
        <PopoverAnchor :reference="anchor ?? undefined" />
        <PopoverContent
            v-if="post"
            :aria-label="t('social.post.published.label', { author: author.name, when })"
            align="start"
            class="w-[min(24rem,calc(100vw-2rem))] gap-0 p-0"
            side="right"
        >
            <header class="flex items-center gap-2 border-b px-4 py-3">
                <p class="min-w-0 flex-1 truncate text-sm font-semibold tabular-nums">
                    {{ when }}
                    <span class="ml-1 inline-flex items-center gap-1 text-xs font-normal text-muted-foreground">
                        <CircleCheck aria-hidden="true" class="size-3.5" />
                        {{ t('social.post.published.state') }}
                    </span>
                </p>
                <Button
                    :aria-label="t('social.post.published.details')"
                    size="icon-sm"
                    variant="ghost"
                    @click="emit('details', post)"
                >
                    <Maximize2 />
                </Button>
            </header>
            <div class="flex gap-3 px-4 py-3">
                <div class="flex min-w-0 flex-1 flex-col gap-2">
                    <div class="flex min-w-0 items-center gap-2">
                        <ChannelAvatar
                            :avatar-url="author.avatarUrl"
                            :name="author.name"
                            :network="post.network"
                            size="sm"
                        />
                        <p class="truncate text-sm font-semibold">{{ author.name }}</p>
                    </div>
                    <p
                        v-if="text"
                        class="max-h-64 overflow-y-auto text-sm leading-relaxed break-words whitespace-pre-line"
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
                </div>
                <div v-if="images.length" class="relative size-24 shrink-0 overflow-hidden rounded-md border">
                    <img :src="images[0]" alt="" class="size-full object-cover" />
                    <span
                        v-if="images.length > 1"
                        class="absolute right-1 bottom-1 rounded bg-background/90 px-1 text-[11px] font-medium tabular-nums"
                        >+{{ images.length - 1 }}</span
                    >
                </div>
            </div>
            <footer v-if="liveUrl" class="flex justify-end border-t px-4 py-3">
                <Button as-child size="sm" variant="outline">
                    <a :href="liveUrl" rel="noopener noreferrer" target="_blank">
                        <ExternalLink data-icon="inline-start" />
                        {{ t('social.post.published.live') }}
                    </a>
                </Button>
            </footer>
        </PopoverContent>
    </Popover>
</template>
