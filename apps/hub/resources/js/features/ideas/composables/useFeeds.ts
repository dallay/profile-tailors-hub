import { router } from '@inertiajs/vue3';
import { computed, ref, type Ref } from 'vue';
import type { IdeaInput } from '@/features/ideas/composables/useIdeaBoard';
import { useRequestErrors } from '@/features/ideas/composables/useRequestErrors';
import type { IdeaDraft, TagColor } from '@/features/ideas/domain/board';
import type { FeedItem } from '@/features/ideas/domain/feeds';
import { post } from '@/lib/workspace-requests';

/** The feeds page's requests. Each one that changes the feeds reloads them from the server. */
export function useFeeds(workspaceId: Ref<string>, csrfToken: Ref<string>) {
    const busy = ref(false);
    const error = ref<string | null>(null);
    /** Articles saved as ideas while this page was open. */
    const saved = ref(new Set<string>());
    const ideas = computed(() => `/w/${workspaceId.value}/ideas`);
    const feeds = computed(() => `${ideas.value}/feeds`);
    const { explain } = useRequestErrors('ideas.feeds.errors');
    const ideaErrors = useRequestErrors('ideas.errors');

    const reload = (only = ['reading']) =>
        new Promise<void>((resolve) => router.reload({ only, onFinish: () => resolve() }));

    /** Runs one request; true when it worked. A failure is shown instead. */
    async function run(request: () => Promise<unknown>, after: () => Promise<void> = reload): Promise<boolean> {
        if (busy.value) return false;
        busy.value = true;
        error.value = null;
        try {
            await request();
            await after();
            return true;
        } catch (reason) {
            error.value = explain(reason);
            return false;
        } finally {
            busy.value = false;
        }
    }

    const follow = (url: string) => run(() => post(feeds.value, { url }, csrfToken.value));
    const unfollow = (id: string) => run(() => post(`${feeds.value}/${id}/delete`, {}, csrfToken.value));
    const refresh = () => run(() => post(`${feeds.value}/refreshes`, {}, csrfToken.value));

    /** An article as a new idea: its title, summary and link, and its image once the library has a copy. */
    function draftOf(item: FeedItem): IdeaDraft {
        return {
            title: item.title,
            body: [item.summary, item.url].filter(Boolean).join('\n\n'),
            sourceUrl: item.url,
            image: item.imageUrl
                ? async () =>
                      (await post<{ id: string }>(`${feeds.value}/items/${item.id}/image`, {}, csrfToken.value)).id
                : null,
        };
    }

    /**
     * Saves the idea written from an article. `attempt` names one editor opening, so a retry after
     * a lost answer saves one idea.
     */
    async function saveIdea(item: FeedItem, input: IdeaInput, attempt: string): Promise<boolean> {
        if (busy.value) return false;
        busy.value = true;
        error.value = null;
        try {
            await post(
                ideas.value,
                {
                    title: input.title,
                    body: input.body,
                    tag_ids: input.tagIds,
                    media_ids: input.mediaIds,
                    group_id: input.groupId ?? null,
                    private: input.private ?? false,
                    source_url: input.sourceUrl ?? null,
                    request_key: attempt,
                },
                csrfToken.value,
            );
            saved.value = new Set(saved.value).add(item.id);
            return true;
        } catch (reason) {
            error.value = ideaErrors.explain(reason);
            return false;
        } finally {
            busy.value = false;
        }
    }

    /** Adds a board tag from the editor and returns its id, or null when the server refused it. */
    async function createTag(name: string, color: TagColor): Promise<string | null> {
        error.value = null;
        try {
            const created = await post<{ id: string }>(`${ideas.value}/tags`, { name, color }, csrfToken.value);
            await reload(['labels']);
            return created.id;
        } catch (reason) {
            error.value = ideaErrors.explain(reason);
            return null;
        }
    }

    return { busy, error, saved, follow, unfollow, refresh, draftOf, saveIdea, createTag };
}
