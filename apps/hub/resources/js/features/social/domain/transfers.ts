/** What a transfer would move, as the server's dry run reports it. */
export type TransferBlocker = { code: string; count: number };
export type TransferCounts = {
    posts: number;
    ideas: number;
    media: number;
    connections: number;
    schedules: number;
    blockers: TransferBlocker[];
};
export type TransferStatus = 'pending' | 'rejected' | 'cancelled' | 'applied' | 'undone';
export type TransferRequest = {
    id: string;
    author: string;
    mine: boolean;
    status: TransferStatus;
    preview: TransferCounts;
    requested_at: number;
    decided_at: number | null;
    undone_at: number | null;
    can_decide: boolean;
    can_undo: boolean;
};
export type TransferOverview = { private: TransferCounts; requests: TransferRequest[] };
export type UndoPreview = {
    restore_posts: number;
    restore_media: number;
    kept_posts: number;
    kept_media: number;
    missing: number;
    blockers: TransferBlocker[];
};
/** A message key and its parameters, which the page translates; `count` picks the plural form. */
export type Message = { key: string; params?: Record<string, string | number>; count?: number };

const messages = 'social.workspaceSharing';

function counted(key: string, count: number): Message {
    return { key: `${messages}.${key}`, params: { count }, count };
}

/** "2 posts · 1 idea · 1 image", one part per kind with something to move, or "Nothing". */
export function movedSummary(counts: Pick<TransferCounts, 'posts' | 'ideas' | 'media'>): Message[] {
    const parts = (['posts', 'ideas', 'media'] as const)
        .filter((kind) => counts[kind] > 0)
        .map((kind) => counted(`count.${kind}`, counts[kind]));
    return parts.length ? parts : [{ key: `${messages}.nothing` }];
}

/** "3 items", for counts that mix kinds. */
export function itemCount(n: number): Message {
    return counted('count.items', n);
}

const blockers: Record<string, (n: number) => Message> = {
    posts_need_images: (n) => counted('blocker.posts_need_images', n),
    images_used_elsewhere: (n) => counted('blocker.images_used_elsewhere', n),
    nothing_to_share: () => ({ key: `${messages}.blocker.nothing_to_share` }),
    author_left: () => ({ key: `${messages}.blocker.author_left` }),
};

/** Words for a blocker code, or `undefined` for one this page does not know. */
export function blockerText(blocker: TransferBlocker): Message | undefined {
    return blockers[blocker.code]?.(blocker.count);
}

export function statusText(status: TransferStatus): Message {
    return { key: `${messages}.status.${status}` };
}

/** What an undo keeps shared, for the confirmation, or `undefined` when it keeps nothing. */
export function keptSummary(undo: UndoPreview): Message[] | undefined {
    const kept = undo.kept_posts + undo.kept_media;
    if (!kept && !undo.missing) return undefined;
    const sentences: Message[] = [];
    if (kept) sentences.push(counted('kept.changed', kept));
    if (undo.missing) sentences.push(counted('kept.missing', undo.missing));
    return sentences;
}
