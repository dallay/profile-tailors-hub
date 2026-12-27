/** The post lists the Social views show, so a list and its tab count can never disagree. */
export type ListView = 'ideas' | 'drafts' | 'queue' | 'published' | 'attention' | 'list';

type Listed = { idea: boolean; state: string };

const pending = ['queued', 'scheduled', 'publishing'];
// Deliveries that did not end cleanly and need a person to look at them.
const attention = ['failed', 'uncertain'];

export function postList<T extends Listed>(posts: readonly T[], view: ListView): T[] {
    switch (view) {
        case 'ideas':
            return posts.filter((post) => post.idea);
        case 'drafts':
            return posts.filter((post) => !post.idea && post.state === 'draft');
        case 'queue':
            return posts.filter((post) => pending.includes(post.state));
        case 'published':
            return posts.filter((post) => post.state === 'published');
        case 'attention':
            return posts.filter((post) => attention.includes(post.state));
        case 'list':
            return posts.filter((post) => !post.idea);
    }
}

/** Tabs shown above the post lists, in display order. */
export const listTabViews = ['queue', 'drafts', 'published', 'attention', 'list'] as const;

/** Exact counts the server keeps for the whole channel; the page holds only one window of posts. */
export type PostCounts = {
    ideas: number;
    drafts: number;
    queue: number;
    published: number;
    attention: number;
    all: number;
    scheduled: number;
    queued: number;
    failed: number;
    uncertain: number;
    measured: number;
};

export function postListTabs(counts: PostCounts): {
    view: (typeof listTabViews)[number];
    count: number;
}[] {
    const of = {
        queue: counts.queue,
        drafts: counts.drafts,
        published: counts.published,
        attention: counts.attention,
        list: counts.all,
    };
    return listTabViews.map((view) => ({ view, count: of[view] }));
}

/** The cursors of the pages before and including the current one, read from a page URL. */
export function pageTrail(url: string): string[] {
    const params = new URL(url, 'http://localhost').searchParams;
    const after = params.get('after');
    if (!after) return [];
    const earlier = (params.get('trail') ?? '').split(',').filter(Boolean);
    return [...earlier, after];
}

/** The page URL that shows the page after the last of `cursors`, or the first page without any. */
export function pageUrl(url: string, cursors: readonly string[]): string {
    const parsed = new URL(url, 'http://localhost');
    const after = cursors.at(-1);
    if (after) parsed.searchParams.set('after', after);
    else parsed.searchParams.delete('after');
    if (cursors.length > 1) parsed.searchParams.set('trail', cursors.slice(0, -1).join(','));
    else parsed.searchParams.delete('trail');
    return parsed.pathname + parsed.search;
}
