import type { PublishingChannelKey } from '@/features/social/domain/composer';

/** A post as the publishing page receives it: a page of a list, or the calendar's visible days. */
export type PublishingPost = {
    idea: boolean;
    media_ids: string[];
    id: string;
    network: PublishingChannelKey;
    revision: number;
    body: string;
    state: string;
    due_at: number | null;
    zone: string | null;
    error: string | null;
    external_id: string | null;
    driver: string;
    visibility: 'private' | 'workspace';
    author: string;
    mine: boolean;
    can_delete: boolean;
    can_publish: boolean;
    can_cancel: boolean;
};

/** A post that went out is history: it opens read-only, and only a later one can be edited. */
export function isPublished(post: Pick<PublishingPost, 'state'>): boolean {
    return post.state === 'published';
}

/**
 * Where a published post can be read on its network. LinkedIn returns the post's URN, which is
 * its feed address; Threads returns only a media id, which no public address is built from.
 */
export function livePostUrl(post: Pick<PublishingPost, 'state' | 'external_id'>): string | null {
    const id = post.external_id;
    if (!isPublished(post) || !id?.startsWith('urn:li:')) return null;
    return `https://www.linkedin.com/feed/update/${id}/`;
}
