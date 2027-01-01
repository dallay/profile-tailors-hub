import type { Hold } from './queue';

export type PublishingChannelKey = 'linkedin' | 'threads';
export type PublishingNetworkFilter = PublishingChannelKey | 'all';
/** When the composer sends a post: now, in the next free queue slot, or at a chosen time. */
export type ScheduleMode = 'now' | 'next' | 'custom';
export type DeliveryTarget = 'live' | 'wiremock' | 'simulated' | null;

/** What the server says a network accepts; see `domain::Capability`. */
export type PublishingCapability = {
    network: PublishingChannelKey;
    maxCharacters: number;
    characterCount: 'unicode_scalar_values';
    maxMedia?: number;
    maxThreadItems?: number;
    mediaTypes?: string[];
    maxMediaBytes?: number;
    maxMediaPixels?: number;
};

export type ChannelSchedule = {
    enabled: boolean;
    timeZone: string;
    slots: { weekday: number; localTime: string }[];
};

export type ChannelMetadata = {
    network: PublishingChannelKey;
    connected: boolean;
    /** Whether the connected account has permission to publish chained replies (Threads). */
    supportsReplies?: boolean;
    /** The account the reader's posts on this channel go out through unless they pick another. */
    account?: string | null;
    /** Whether the reader may change that account's posting schedule. */
    scheduleEditable?: boolean;
    driver: string;
    deliveryTarget: DeliveryTarget;
    schedule: ChannelSchedule;
    upcomingSlots: number[];
    heldSlots: Hold[];
    capabilities: PublishingCapability;
};

export type ChannelMap = Record<PublishingChannelKey, ChannelMetadata>;

export type PostTextStatus = { count: number; max: number; empty: boolean; over: boolean };

/** One editable post inside a Threads thread chain. */
export type ThreadDraftItem = {
    id: string;
    body: string;
    mediaIds: string[];
};

export type ThreadItemEvaluation = {
    id: string;
    body: string;
    mediaIds: string[];
    status: PostTextStatus;
    media: MediaStatus;
};

/** What one channel's post carries of its own; anything left out follows the shared post. */
export type ChannelDraft = { body?: string; mediaIds?: string[]; threadItems?: ThreadDraftItem[] };

export type MediaStatus = { count: number; max: number; over: boolean };

/** One channel's post as it will be sent, measured against that channel's own rules. */
export type ChannelEvaluation = {
    network: PublishingChannelKey;
    body: string;
    mediaIds: string[];
    threadItems?: ThreadItemEvaluation[];
    maxThreadItems: number;
    customized: boolean;
    status: PostTextStatus;
    media: MediaStatus;
};

export const MAX_THREADS_CHAIN_ITEMS = 20;

let threadItemSeq = 0;

export function createThreadItem(body = '', mediaIds: readonly string[] = []): ThreadDraftItem {
    threadItemSeq += 1;
    return { id: `thread-item-${threadItemSeq}`, body, mediaIds: [...mediaIds] };
}

export function addThreadItem(items: readonly ThreadDraftItem[], max = MAX_THREADS_CHAIN_ITEMS): ThreadDraftItem[] {
    if (items.length >= max) return [...items];
    return [...items, createThreadItem()];
}

export function removeThreadItem(items: readonly ThreadDraftItem[], index: number): ThreadDraftItem[] {
    if (items.length <= 1 || index < 0 || index >= items.length) return [...items];
    return items.filter((_, i) => i !== index);
}

export function moveThreadItem(items: readonly ThreadDraftItem[], from: number, to: number): ThreadDraftItem[] {
    if (from === to || from < 0 || to < 0 || from >= items.length || to >= items.length) return [...items];
    const next = [...items];
    const [moved] = next.splice(from, 1);
    next.splice(to, 0, moved);
    return next;
}

export function evaluationInvalid(evaluation: ChannelEvaluation): boolean {
    if (evaluation.threadItems && evaluation.threadItems.length > 0) {
        return (
            evaluation.threadItems.length > evaluation.maxThreadItems ||
            evaluation.threadItems.some((item) => item.status.empty || item.status.over || item.media.over)
        );
    }
    return evaluation.status.empty || evaluation.status.over || evaluation.media.over;
}

export function requiresThreadsReconnect(
    evaluations: readonly ChannelEvaluation[],
    channels: Partial<Record<PublishingChannelKey, Pick<ChannelMetadata, 'connected' | 'supportsReplies'>>>,
): boolean {
    const threadsEval = evaluations.find((item) => item.network === 'threads');
    if (!threadsEval || (threadsEval.threadItems?.length ?? 1) <= 1) return false;
    const meta = channels.threads;
    return Boolean(meta?.connected && meta.supportsReplies === false);
}

const networkNames: Record<string, string> = { linkedin: 'LinkedIn', threads: 'Threads' };

/** A new post goes to every channel it can, unless it was started from one chosen channel. */
export function defaultChannels<T extends string>(selectable: readonly T[], chosen: string | null): T[] {
    const only = selectable.filter((network) => network === chosen);
    return only.length ? only : [...selectable];
}

export function channelDisplayName(network: string): string {
    return networkNames[network] ?? network.charAt(0).toUpperCase() + network.slice(1);
}

/** The networks the server offers, in its order: a network it adds appears without a client change. */
export function channelNetworks(channels: Partial<ChannelMap>): PublishingChannelKey[] {
    return Object.keys(channels) as PublishingChannelKey[];
}

/** Networks the platform has set up that the reader has not connected yet: what "Connect" offers. */
export function connectableNetworks(channels: Partial<ChannelMap>): PublishingChannelKey[] {
    return channelNetworks(channels).filter((network) => {
        const channel = channels[network];
        return channel !== undefined && channel.driver !== 'disabled' && !channel.connected;
    });
}

/** The networks the reader has connected a profile for. */
export function connectedNetworks(channels: ChannelMap): PublishingChannelKey[] {
    return channelNetworks(channels).filter((network) => channels[network].connected);
}

/** Whether a single channel or any channel in the map has an enabled schedule with slots. */
export function hasActiveSchedule(
    channels: Partial<Record<PublishingChannelKey, Pick<ChannelMetadata, 'schedule'>>>,
    network: PublishingNetworkFilter = 'all',
): boolean {
    const keys = network === 'all' ? channelNetworks(channels as Partial<ChannelMap>) : [network];
    return keys.some((key) => {
        const schedule = channels[key]?.schedule;
        return Boolean(schedule?.enabled && schedule.slots.length > 0);
    });
}

/**
 * Resolves the target channel's connection metadata from `ChannelMap`. Rejects network-less
 * requests in all-channels mode so connection actions never silently fall back to LinkedIn.
 */
export function connectionTarget(
    pageNetwork: PublishingNetworkFilter,
    channels: Partial<Record<PublishingChannelKey, Pick<ChannelMetadata, 'driver' | 'deliveryTarget'>>>,
    explicit?: PublishingChannelKey,
): { network: PublishingChannelKey; driver: string; deliveryTarget: DeliveryTarget } {
    const network = explicit ?? (pageNetwork === 'all' ? undefined : pageNetwork);
    if (!network) throw new Error('An explicit channel is required in all-channels mode.');
    const channel = channels[network];
    if (!channel) throw new Error(`Unknown channel: ${network}`);
    return { network, driver: channel.driver, deliveryTarget: channel.deliveryTarget };
}

/**
 * Measures post text the way the server validates it: surrounding whitespace is trimmed and
 * characters are Unicode scalar values, so an emoji counts once, not as two UTF-16 units.
 */
export function postText(text: string, capability: Pick<PublishingCapability, 'maxCharacters'>): PostTextStatus {
    // Code points on purpose: the server counts Rust `char`s, not graphemes or UTF-16 units.
    let count = 0;
    for (const _ of text.trim()) count++;
    return {
        count,
        max: capability.maxCharacters,
        empty: count === 0,
        over: count > capability.maxCharacters,
    };
}

/** Resolves the text one channel sends: its own, or the shared text when it has none. */
export function effectiveChannelBody(
    sharedBody: string,
    drafts: Partial<Record<PublishingChannelKey, ChannelDraft>>,
    channel: PublishingChannelKey,
): string {
    return drafts[channel]?.body ?? sharedBody;
}

/** Measures each selected channel's post, text and images, against that channel's limits. */
export function evaluateChannels(
    selected: readonly PublishingChannelKey[],
    shared: { body: string; mediaIds: readonly string[] },
    drafts: Partial<Record<PublishingChannelKey, ChannelDraft>>,
    capabilities: Partial<
        Record<PublishingChannelKey, Pick<PublishingCapability, 'maxCharacters' | 'maxMedia' | 'maxThreadItems'>>
    >,
): ChannelEvaluation[] {
    return selected.flatMap((network) => {
        const capability = capabilities[network];
        if (!capability) return [];
        const draft = drafts[network];
        const max = capability.maxMedia ?? 1;
        const maxThreadItems = capability.maxThreadItems ?? (network === 'threads' ? MAX_THREADS_CHAIN_ITEMS : 1);
        const rawThreadItems = network === 'threads' ? draft?.threadItems : undefined;
        if (rawThreadItems && rawThreadItems.length > 0) {
            const evaluatedItems: ThreadItemEvaluation[] = rawThreadItems.map((item) => ({
                id: item.id,
                body: item.body,
                mediaIds: [...item.mediaIds],
                status: postText(item.body, capability),
                media: { count: item.mediaIds.length, max, over: item.mediaIds.length > max },
            }));
            const root = evaluatedItems[0];
            return [
                {
                    network,
                    body: root.body,
                    mediaIds: root.mediaIds,
                    threadItems: evaluatedItems,
                    maxThreadItems,
                    customized: draft?.body !== undefined || draft?.mediaIds !== undefined || rawThreadItems.length > 1,
                    status: root.status,
                    media: root.media,
                },
            ];
        }
        const body = effectiveChannelBody(shared.body, drafts, network);
        const mediaIds = [...(draft?.mediaIds ?? shared.mediaIds)];
        return [
            {
                network,
                body,
                mediaIds,
                maxThreadItems,
                customized: draft?.body !== undefined || draft?.mediaIds !== undefined,
                status: postText(body, capability),
                media: { count: mediaIds.length, max, over: mediaIds.length > max },
            },
        ];
    });
}

/** Whether the composer can save a draft or idea: needs a channel, non-empty text, and no active uploads. */
export function canSaveComposer(
    evaluations: readonly (Pick<ChannelEvaluation, 'status'> &
        Partial<Pick<ChannelEvaluation, 'threadItems' | 'maxThreadItems'>>)[],
    uploads = 0,
): boolean {
    return (
        evaluations.length > 0 &&
        uploads === 0 &&
        evaluations.every((item) => {
            if (item.threadItems && item.threadItems.length > 0) {
                const maxItems = item.maxThreadItems ?? MAX_THREADS_CHAIN_ITEMS;
                return item.threadItems.length <= maxItems && item.threadItems.every((entry) => !entry.status.empty);
            }
            return !item.status.empty;
        })
    );
}

/** Whether the composer can publish, queue, or schedule: every channel must meet its text and media limits. */
export function canSendComposer(
    evaluations: readonly (Pick<ChannelEvaluation, 'status' | 'media'> &
        Partial<Pick<ChannelEvaluation, 'threadItems' | 'maxThreadItems'>>)[],
    uploads = 0,
): boolean {
    return (
        canSaveComposer(evaluations, uploads) &&
        evaluations.every((item) => {
            if (item.threadItems && item.threadItems.length > 0) {
                return item.threadItems.every((entry) => !entry.status.over && !entry.media.over);
            }
            return !item.status.over && !item.media.over;
        })
    );
}

/** Returns selected channels that are not yet connected. */
export function disconnectedChannels(
    selected: readonly PublishingChannelKey[],
    channels: Record<PublishingChannelKey, Pick<ChannelMetadata, 'connected'>>,
): PublishingChannelKey[] {
    return selected.filter((network) => !channels[network].connected);
}

/** Returns selected channels that have no free queue slot in the next 14 days. */
export function unqueueableChannels(
    selected: readonly PublishingChannelKey[],
    channels: Record<PublishingChannelKey, Pick<ChannelMetadata, 'upcomingSlots' | 'heldSlots'>>,
    editingId?: string,
): PublishingChannelKey[] {
    return selected.filter((network) => {
        const taken = new Set(
            channels[network].heldSlots.filter((hold) => !editingId || hold.post !== editingId).map((hold) => hold.at),
        );
        return !channels[network].upcomingSlots.some((slot) => !taken.has(slot));
    });
}

/** Only a live delivery target creates a public post, so only that path asks before sending. */
export function confirmsBeforePublishing(target: DeliveryTarget): boolean {
    return target === 'live';
}

export function anyChannelConfirmsPublish(
    selected: readonly PublishingChannelKey[],
    channels: Record<PublishingChannelKey, Pick<ChannelMetadata, 'deliveryTarget'>>,
): boolean {
    return selected.some((network) => confirmsBeforePublishing(channels[network].deliveryTarget));
}

export function formatBatchErrors(body: unknown): string | null {
    if (!body || typeof body !== 'object') return null;
    const errors = (body as { errors?: unknown }).errors;
    if (!errors || typeof errors !== 'object') return null;
    const parts: string[] = [];
    for (const [key, value] of Object.entries(errors as Record<string, unknown>)) {
        const prefix = key === 'linkedin' ? 'LinkedIn: ' : key === 'threads' ? 'Threads: ' : '';
        if (Array.isArray(value)) {
            for (const item of value) {
                if (typeof item === 'string' && item.trim()) parts.push(`${prefix}${item}`);
            }
        } else if (typeof value === 'string' && value.trim()) {
            parts.push(`${prefix}${value}`);
        }
    }
    return parts.length ? parts.join(' ') : null;
}
