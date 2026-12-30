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
