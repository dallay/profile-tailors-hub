<script lang="ts" setup>
import { Link } from '@inertiajs/vue3';
import { CircleAlert, Ellipsis, Plus, RefreshCw } from '@lucide/vue';
import { computed, ref, toRef } from 'vue';
import { useI18n } from 'vue-i18n';
import ActionAlert from '@/components/ActionAlert.vue';
import ActionEmptyState from '@/components/ActionEmptyState.vue';
import ConfirmActionDialog from '@/components/ConfirmActionDialog.vue';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Spinner } from '@/components/ui/spinner';
import FeedItemCard from '@/modules/ideas/presentation/components/FeedItemCard.vue';
import IdeaEditorDialog from '@/modules/ideas/presentation/components/IdeaEditorDialog.vue';
import NewFeedDialog from '@/modules/ideas/presentation/components/NewFeedDialog.vue';
import { useFeeds } from '@/modules/ideas/application/useFeeds';
import type { IdeaInput } from '@/modules/ideas/application/useIdeaBoard';
import type { IdeaDraft, IdeaGroup, IdeaTag } from '@/modules/ideas/domain/board';
import { timeAgo, type Feed, type FeedItem, type FeedReading } from '@/modules/ideas/domain/feeds';
import { cn } from '@/lib/utils';
import WorkspaceShell from '@/pages/Workspaces/WorkspaceShell.vue';

const props = defineProps<{
    activeWorkspace: { id: string; name: string; role: string };
    reading: FeedReading;
    /** The board's columns and tags, for filing an article as an idea. */
    labels: { groups: IdeaGroup[]; tags: IdeaTag[] };
    csrfToken: string;
    unsplash?: boolean;
}>();

const { t, locale } = useI18n();
const workspaceId = computed(() => props.activeWorkspace.id);
const { busy, error, saved, follow, unfollow, refresh, draftOf, saveIdea, createTag } = useFeeds(
    workspaceId,
    toRef(props, 'csrfToken'),
);
const base = computed(() => `/w/${workspaceId.value}/ideas/feeds`);
// Relative times are read against the moment the page arrived.
const now = computed(() => (props.reading ? Math.floor(Date.now() / 1000) : 0));
const refreshed = computed(() =>
    props.reading.refreshedAt === null ? null : timeAgo(props.reading.refreshedAt, now.value, locale.value),
);
const status = ref('');

const adding = ref(false);
function add() {
    error.value = null;
    adding.value = true;
}
async function submitFeed(url: string) {
    if (await follow(url)) {
        adding.value = false;
        status.value = t('ideas.feeds.followed');
    }
}

const leaving = ref<Feed | null>(null);
async function confirmUnfollow() {
    if (leaving.value && (await unfollow(leaving.value.id))) leaving.value = null;
}

async function refreshAll() {
    if (await refresh()) status.value = t('ideas.feeds.refreshedNow');
}

// "Save as idea" opens the idea editor filled from the article, to file and tag it first.
const article = ref<FeedItem | null>(null);
const draft = ref<IdeaDraft | null>(null);
const editorOpen = ref(false);
let attempt = '';
const destinations = computed(() =>
    [null, ...props.labels.groups].map((group) => ({
        id: group?.id ?? null,
        label: !group
            ? t('ideas.groups.unassigned')
            : (group.name ?? (group.preset ? t(`ideas.groups.${group.preset}`) : '')),
    })),
);

function writeIdea(item: FeedItem) {
    error.value = null;
    article.value = item;
    draft.value = draftOf(item);
    attempt = `feed:${crypto.randomUUID()}`;
    editorOpen.value = true;
}

async function save(input: IdeaInput) {
    const item = article.value;
    if (!item || !(await saveIdea(item, input, attempt))) return;
    editorOpen.value = false;
    status.value = t('ideas.feeds.savedStatus', { title: input.title || item.title });
}

const chip = (active: boolean) =>
    cn(
        'inline-flex h-8 max-w-56 items-center gap-1.5 rounded-full border px-3 text-sm transition-colors focus-visible:ring-2 focus-visible:ring-ring focus-visible:outline-none',
        active && 'border-primary bg-primary text-primary-foreground',
        !active && 'bg-background hover:bg-muted',
    );
</script>

<template>
    <WorkspaceShell :title="t('ideas.feeds.title')">
        <template #toolbar>
            <Button size="sm" @click="add()">
                <Plus />
                {{ t('ideas.feeds.new') }}
            </Button>
        </template>
        <div class="flex flex-wrap items-end justify-between gap-3">
            <div class="grid gap-1">
                <h1 class="text-2xl font-semibold tracking-tight">{{ t('ideas.feeds.title') }}</h1>
                <p class="text-sm text-muted-foreground">{{ t('ideas.feeds.description') }}</p>
            </div>
            <div v-if="reading.feeds.length" class="flex items-center gap-2 text-sm text-muted-foreground">
                <span v-if="refreshed">{{ t('ideas.feeds.lastRefreshed', { time: refreshed }) }}</span>
                <Button :disabled="busy" size="sm" variant="outline" @click="refreshAll">
                    <Spinner v-if="busy" data-icon="inline-start" />
                    <RefreshCw v-else data-icon="inline-start" />
                    {{ t('ideas.feeds.refresh') }}
                </Button>
            </div>
        </div>
        <p aria-live="polite" class="sr-only">{{ status }}</p>
        <ActionAlert v-if="error && !adding && !editorOpen" :message="error" />

        <ActionEmptyState
            v-if="!reading.feeds.length"
            :actions="[{ label: t('ideas.feeds.empty.action'), onClick: () => add() }]"
            :description="t('ideas.feeds.empty.description')"
            :title="t('ideas.feeds.empty.title')"
            class="border border-dashed"
        />
        <template v-else>
            <nav :aria-label="t('ideas.feeds.filter')">
                <ul class="flex flex-wrap gap-2">
                    <li>
                        <Link
                            :aria-current="reading.selected === null ? 'page' : undefined"
                            :class="chip(reading.selected === null)"
                            :href="base"
                            preserve-scroll
                        >
                            {{ t('ideas.feeds.all') }}
                        </Link>
                    </li>
                    <li v-for="feed in reading.feeds" :key="feed.id" class="flex items-center">
                        <Link
                            :aria-current="reading.selected === feed.id ? 'page' : undefined"
                            :class="chip(reading.selected === feed.id)"
                            :href="`${base}?feed=${feed.id}`"
                            preserve-scroll
                        >
                            <CircleAlert
                                v-if="feed.error"
                                aria-hidden="true"
                                class="size-3.5 shrink-0 text-destructive"
                            />
                            <span class="truncate">{{ feed.title }}</span>
                            <span v-if="feed.error" class="sr-only">{{ t(`ideas.feeds.failures.${feed.error}`) }}</span>
                        </Link>
                        <DropdownMenu>
                            <DropdownMenuTrigger as-child>
                                <Button
                                    :aria-label="t('ideas.feeds.actions', { feed: feed.title })"
                                    class="size-7"
                                    size="icon"
                                    variant="ghost"
                                >
                                    <Ellipsis />
                                </Button>
                            </DropdownMenuTrigger>
                            <DropdownMenuContent align="start">
                                <DropdownMenuItem v-if="feed.siteUrl" as-child>
                                    <a :href="feed.siteUrl" rel="noopener noreferrer" target="_blank">
                                        {{ t('ideas.feeds.visitSite') }}
                                    </a>
                                </DropdownMenuItem>
                                <DropdownMenuItem v-if="feed.canDelete" variant="destructive" @select="leaving = feed">
                                    {{ t('ideas.feeds.unfollow') }}
                                </DropdownMenuItem>
                            </DropdownMenuContent>
                        </DropdownMenu>
                    </li>
                </ul>
            </nav>
            <ul v-if="reading.feeds.some((feed) => feed.error)" class="grid gap-1 text-sm text-destructive">
                <template v-for="feed in reading.feeds" :key="feed.id">
                    <li v-if="feed.error && (reading.selected === null || reading.selected === feed.id)">
                        {{
                            t('ideas.feeds.failing', {
                                feed: feed.title,
                                reason: t(`ideas.feeds.failures.${feed.error}`),
                            })
                        }}
                    </li>
                </template>
            </ul>
            <p v-if="!reading.items.length" class="text-sm text-muted-foreground">{{ t('ideas.feeds.noArticles') }}</p>
            <ul v-else class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3 2xl:grid-cols-4">
                <li v-for="item in reading.items" :key="item.id">
                    <FeedItemCard
                        :busy="busy"
                        :item="item"
                        :now="now"
                        :saved="saved.has(item.id)"
                        @save="writeIdea(item)"
                    />
                </li>
            </ul>
        </template>

        <IdeaEditorDialog
            v-model:open="editorOpen"
            :busy="busy"
            :can-delete="false"
            :create-tag="createTag"
            :csrf-token="csrfToken"
            :destinations="destinations"
            :draft="draft"
            :error="editorOpen ? error : null"
            :group-id="null"
            :idea-id="null"
            :load="async () => null"
            :tags="labels.tags"
            :unsplash="unsplash ? `/w/${workspaceId}/unsplash-photos` : undefined"
            :workspace-id="workspaceId"
            @save="save"
        />
        <NewFeedDialog v-model:open="adding" :busy="busy" :error="error" @follow="submitFeed" />
        <ConfirmActionDialog
            :busy="busy"
            :confirm-label="t('ideas.feeds.unfollow')"
            :description="t('ideas.feeds.unfollowDescription')"
            :open="leaving !== null"
            :title="t('ideas.feeds.unfollowTitle', { feed: leaving?.title ?? '' })"
            confirm-variant="destructive"
            @confirm="confirmUnfollow"
            @update:open="!$event && (leaving = null)"
        />
    </WorkspaceShell>
</template>
