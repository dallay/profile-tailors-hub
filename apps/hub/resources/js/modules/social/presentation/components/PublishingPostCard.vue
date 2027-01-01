<script lang="ts" setup>
import { AtSign, ExternalLink, Eye, Lock, SquarePen } from '@lucide/vue';
import { computed, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { Avatar, AvatarBadge, AvatarFallback } from '@/components/ui/avatar';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Separator } from '@/components/ui/separator';
import { isEditable, livePostUrl } from '@/modules/social/domain/posts';
import PublishingImageGrid from './PublishingImageGrid.vue';

export type PostCardEntry = {
    id: string;
    body: string;
    state: string;
    error: string | null;
    author: string;
    mine: boolean;
    visibility?: 'private' | 'workspace';
    driver?: string;
    external_id?: string | null;
    thread_items?: { position: number; body: string }[];
    can_cancel?: boolean;
};

const props = defineProps<{
    entry: PostCardEntry;
    network: 'linkedin' | 'threads';
    /** Image URLs, in the order the post shows them. */
    images?: string[];
    stateLabel: (state: string) => string;
    errorLabel: (error: string) => string;
}>();
const emit = defineEmits<{ edit: [entryId: string] }>();
const { t } = useI18n();

// Long posts fold like the networks fold them in a feed.
const fold = 240;
const expanded = ref(false);
const text = computed(() => props.entry.body.trim());
const folded = computed(() => !expanded.value && Array.from(text.value).length > fold);
const visible = computed(() =>
    folded.value ? Array.from(text.value).slice(0, fold).join('').trimEnd() + '…' : text.value,
);
const initials = computed(() =>
    props.entry.author
        .split(/\s+/)
        .filter(Boolean)
        .slice(0, 2)
        .map((part) => part[0]?.toUpperCase())
        .join(''),
);
const badgeVariant = computed(() => {
    if (props.entry.state === 'failed') return 'destructive';
    if (props.entry.state === 'published') return 'secondary';
    return 'outline';
});
const editable = computed(() => isEditable(props.entry));
const liveUrl = computed(() => livePostUrl({ state: props.entry.state, external_id: props.entry.external_id ?? null }));
</script>

<template>
    <article
        class="group/post relative flex min-w-0 flex-col overflow-hidden rounded-xl border bg-card text-card-foreground shadow-xs transition-colors hover:border-ring/60"
    >
        <!-- The whole card opens the post; its own controls sit above this button. -->
        <button class="absolute inset-0 z-0 rounded-xl" type="button" @click="emit('edit', entry.id)">
            <span class="sr-only"
                >{{ text || t('social.post.card.emptyPost') }}
                {{ entry.mine ? '' : t('social.post.card.byAuthor', { author: entry.author }) }}</span
            >
        </button>
        <div class="pointer-events-none flex min-w-0 flex-col gap-3 p-4">
            <header class="flex min-w-0 items-center gap-3">
                <Avatar class="shrink-0">
                    <AvatarFallback class="text-xs font-medium">{{ initials || '?' }}</AvatarFallback>
                    <AvatarBadge class="bg-foreground text-background">
                        <AtSign v-if="network === 'threads'" />
                        <span v-else aria-hidden="true" class="text-[0.45rem] leading-none font-bold">in</span>
                    </AvatarBadge>
                </Avatar>
                <div class="min-w-0 flex-1">
                    <p class="truncate text-sm font-semibold">{{ entry.author }}</p>
                    <p class="truncate text-xs text-muted-foreground">
                        {{ network === 'threads' ? 'Threads' : 'LinkedIn' }}
                        <template v-if="entry.driver === 'simulated'">
                            · {{ t('social.post.card.simulation') }}</template
                        >
                    </p>
                </div>
                <Badge v-if="entry.thread_items && entry.thread_items.length > 1" variant="outline">
                    {{ t('social.post.card.threadCount', { count: entry.thread_items.length }) }}
                </Badge>
                <Badge v-if="entry.visibility === 'private'" variant="outline">
                    <Lock aria-hidden="true" />
                    {{ t('social.post.card.private') }}
                </Badge>
                <Badge :variant="badgeVariant">{{ stateLabel(entry.state) }}</Badge>
            </header>
            <p v-if="text" class="text-sm leading-relaxed break-words whitespace-pre-line">
                {{ visible }}
                <button
                    v-if="folded || expanded"
                    class="pointer-events-auto relative z-10 font-medium text-muted-foreground hover:text-foreground hover:underline"
                    type="button"
                    @click="expanded = !expanded"
                >
                    {{ expanded ? t('social.post.card.seeLess') : t('social.post.card.seeMore') }}
                </button>
            </p>
            <p v-else class="text-sm text-muted-foreground italic">{{ t('social.post.card.emptyPost') }}</p>
            <PublishingImageGrid v-if="images?.length" :images="images" class="max-w-md" />
            <output v-if="entry.error" class="block text-sm text-destructive">{{ errorLabel(entry.error) }}</output>
        </div>
        <Separator />
        <footer class="relative z-10 flex min-w-0 flex-wrap items-center gap-2 bg-muted/30 px-4 py-2.5">
            <p class="min-w-0 flex-1 truncate text-xs text-muted-foreground">
                {{
                    entry.mine
                        ? t('social.post.card.createdByYou')
                        : t('social.post.card.createdBy', { author: entry.author })
                }}
            </p>
            <Button v-if="liveUrl" as-child size="sm" variant="outline">
                <a :href="liveUrl" rel="noopener noreferrer" target="_blank">
                    <ExternalLink data-icon="inline-start" />
                    {{ t('social.post.published.live') }}
                </a>
            </Button>
            <Button v-if="editable" size="sm" variant="outline" @click="emit('edit', entry.id)">
                <SquarePen data-icon="inline-start" />
                {{ t('social.post.card.edit') }}
            </Button>
            <Button v-else size="sm" variant="outline" @click="emit('edit', entry.id)">
                <Eye data-icon="inline-start" />
                {{ t('social.post.card.viewDetails') }}
            </Button>
        </footer>
    </article>
</template>
