import type { PublishingChannelKey } from '@/modules/social/domain/composer';

/** One ordered post inside a Threads multi-post chain. */
export type ThreadItem = {
    position: number;
    body: string;
    media_ids: string[];
    state: string;
    external_id: string | null;
    error: string | null;
};

/** A post as the publishing page receives it: a page of a list, or the calendar's visible days. */
export type PublishingPost = {
    media_ids: string[];
    thread_items?: ThreadItem[];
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
    /** The account it goes out through, once scheduled. */
    account_id?: string | null;
};

/**
 * A post that went out is history: it opens read-only, and only a later one can be edited. A test
 * result went out too, to the test target (WireMock) instead of the network.
 */
export function isPublished(post: Pick<PublishingPost, 'state'>): boolean {
    return post.state === 'published' || post.state === 'mocked';
}

/**
 * Where a published post can be read on its network. LinkedIn returns the post's URN, which is
 * its feed address; Threads returns only a media id, which no public address is built from.
 */
export function livePostUrl(post: Pick<PublishingPost, 'state' | 'external_id'>): string | null {
    const id = post.external_id;
    if (post.state !== 'published' || !id?.startsWith('urn:li:')) return null;
    return `https://www.linkedin.com/feed/update/${id}/`;
}

/** What the reader may do to a post that has not gone out, beside its calendar entry. */
export type PostActions = {
    publish: boolean;
    reschedule: boolean;
    edit: boolean;
    moveToDrafts: boolean;
    duplicate: boolean;
    cancel: boolean;
    delete: boolean;
};

const SENDABLE = new Set(['draft', 'cancelled', 'failed', 'scheduled']);

/** Whether a post can still be opened and modified in the composer. */
export function isEditable(post: Pick<PublishingPost, 'state'> & { can_cancel?: boolean }): boolean {
    // Changing a waiting post takes it off the queue, which only who may cancel it can do.
    return SENDABLE.has(post.state) && (post.state !== 'scheduled' || Boolean(post.can_cancel));
}

/**
 * The actions a post's state allows, as the server's transition table has them, narrowed by what the
 * reader may do. A published post, or one on its way out, allows none but duplicating it.
 */
export function postActions(
    post: Pick<PublishingPost, 'state' | 'can_publish' | 'can_cancel' | 'can_delete'>,
): PostActions {
    // Changing a waiting post takes it off the queue, which only who may cancel it can do.
    const waiting = ['scheduled', 'queued'].includes(post.state);
    const changeable = !waiting || post.can_cancel;
    const sendable = isEditable(post);
    return {
        publish: sendable && post.can_publish,
        reschedule: sendable && post.can_publish,
        edit: sendable,
        moveToDrafts: ['cancelled', 'failed', 'scheduled', 'queued'].includes(post.state) && changeable,
        duplicate: true,
        cancel: waiting && post.can_cancel,
        delete: post.can_delete && ['draft', 'cancelled'].includes(post.state),
    };
}
