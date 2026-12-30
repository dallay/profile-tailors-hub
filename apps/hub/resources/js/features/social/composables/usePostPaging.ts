import { router, usePage } from '@inertiajs/vue3';
import { computed, ref, type ComputedRef } from 'vue';
import type { ListView, PostCounts } from '@/features/social/domain/lists';

type PagedPosts = { nextCursor: string | null; prevCursor: string | null; postCounts: PostCounts };

/** Keyset paging through the list shown. */
export function usePostPaging(props: PagedPosts, listView: ComputedRef<ListView>) {
    const page = usePage();
    // A page names only the cursor next to it (`after` or `before`), so its URL stays short however
    // deep the reader goes, and a reload, a shared link or the back button shows the same page.
    const paging = ref(false);

    // The exact number of posts in the list shown; the cursors decide which way the pager can go.
    const listTotal = computed(() => {
        const counts = props.postCounts;
        const totals: Record<ListView, number> = {
            ideas: counts.ideas,
            drafts: counts.drafts,
            queue: counts.queue,
            published: counts.published,
            attention: counts.attention,
            list: counts.all,
        };
        return totals[listView.value];
    });

    function showPage(key: 'after' | 'before', cursor: string) {
        if (paging.value) return;
        paging.value = true;
        const url = new URL(page.url, 'http://localhost');
        url.searchParams.delete('after');
        url.searchParams.delete('before');
        url.searchParams.set(key, cursor);
        router.get(
            url.pathname + url.search,
            {},
            { preserveState: true, preserveScroll: true, onFinish: () => (paging.value = false) },
        );
    }

    function nextPage() {
        if (props.nextCursor) showPage('after', props.nextCursor);
    }

    function previousPage() {
        if (props.prevCursor) showPage('before', props.prevCursor);
    }

    return { paging, listTotal, nextPage, previousPage };
}
