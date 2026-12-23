/** The post lists the Social views show, so a list and its tab count can never disagree. */
export type ListView = 'ideas' | 'drafts' | 'queue' | 'published' | 'list';

type Listed = { idea: boolean; state: string };

const pending = ['queued', 'scheduled', 'publishing'];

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
        case 'list':
            return posts.filter((post) => !post.idea);
    }
}

/** Tabs shown above the post lists, in display order. */
export const listTabViews = ['queue', 'drafts', 'published', 'list'] as const;

export function postListTabs(posts: readonly Listed[]): { view: (typeof listTabViews)[number]; count: number }[] {
    return listTabViews.map((view) => ({ view, count: postList(posts, view).length }));
}
