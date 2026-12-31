import { router } from '@inertiajs/vue3';
import { computed, ref, type Ref } from 'vue';
import { useRequestErrors } from '@/features/ideas/composables/useRequestErrors';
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

    const reload = () =>
        new Promise<void>((resolve) => router.reload({ only: ['reading'], onFinish: () => resolve() }));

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

    /** Keeps an article on the board as a shared idea that links back to it. */
    function saveAsIdea(item: FeedItem) {
        const idea = {
            title: item.title.slice(0, 200),
            body: item.summary,
            source_url: item.url,
            // A retried click saves one idea, should the first answer be lost.
            request_key: `feed:${item.id}`,
        };
        return run(
            () => post(ideas.value, idea, csrfToken.value),
            async () => {
                saved.value = new Set(saved.value).add(item.id);
            },
        );
    }

    return { busy, error, saved, follow, unfollow, refresh, saveAsIdea };
}
