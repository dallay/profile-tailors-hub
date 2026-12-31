/** The post lists the Social views show, so a list and its tab count can never disagree. */
export type ListView = 'drafts' | 'queue' | 'published' | 'attention' | 'list';

type Listed = { state: string };

const pending = ['queued', 'scheduled', 'publishing'];
// Deliveries that did not end cleanly and need a person to look at them.
const attention = ['failed', 'uncertain'];

export function postList<T extends Listed>(posts: readonly T[], view: ListView): T[] {
    switch (view) {
        case 'drafts':
            return posts.filter((post) => post.state === 'draft');
        case 'queue':
            return posts.filter((post) => pending.includes(post.state));
        case 'published':
            return posts.filter((post) => post.state === 'published');
        case 'attention':
            return posts.filter((post) => attention.includes(post.state));
        case 'list':
            return [...posts];
    }
}

/** Tabs shown above the post lists, in display order. */
export const listTabViews = ['queue', 'drafts', 'published', 'attention', 'list'] as const;

/** Exact counts the server keeps for the whole channel; the page holds only one window of posts. */
export type PostCounts = {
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
