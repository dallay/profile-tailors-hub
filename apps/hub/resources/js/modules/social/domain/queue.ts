/** `mine`: written by the reader, so it sits in the reader's own queue. */
type QueuedPost = { id: string; due_at: number | null; mine: boolean; network?: string };
export type QueueItem<Post extends QueuedPost, Network extends string = string> = {
    at: number;
    post?: Post;
    network?: Network;
};
export type QueueDay<Post extends QueuedPost, Network extends string = string> = {
    day: string;
    items: QueueItem<Post, Network>[];
};
/**
 * A slot of the reader's queue and how many pending posts hold it. `post` names the one holder
 * when there is exactly one and the reader may see it.
 */
export type Hold = { at: number; count: number; post: string | null };
export type ChannelSlots<Network extends string = string> = {
    network: Network;
    slots: readonly number[];
    held?: readonly Hold[];
};

/**
 * The earliest slot no pending post holds. A slot two posts share stays taken when one of them is
 * edited; only a slot the edited post holds alone is set aside.
 */
export function nextFreeSlot(slots: readonly number[], holds: readonly Hold[], editing?: string): number | undefined {
    return slots.find(
        (at) =>
            !holds.some(
                (hold) => hold.at === at && !(editing !== undefined && hold.count === 1 && hold.post === editing),
            ),
    );
}

function isChannelSlots<Network extends string>(
    slots: readonly number[] | readonly ChannelSlots<Network>[],
): slots is readonly ChannelSlots<Network>[] {
    return slots.length > 0 && typeof slots[0] === 'object';
}

// A posting slot that already holds one of the reader's posts is shown as that post, never as an
// open slot. Teammates' shared posts are listed too, but they are sent from their author's own
// queue, so they never take the reader's slots. `held` are the slots the server knows are taken,
// also by posts beyond the page that is shown.
export function queueDays<Post extends QueuedPost, Network extends string = string>(
    posts: Post[],
    slots: readonly number[] | readonly ChannelSlots<Network>[],
    zone: string,
    held: readonly Hold[] = [],
): QueueDay<Post, Network>[] {
    const items: QueueItem<Post, Network>[] = posts.flatMap((post) =>
        post.due_at === null
            ? []
            : [
                  {
                      at: post.due_at,
                      post,
                  },
              ],
    );
    const channelOrder = new Map<string, number>();
    if (isChannelSlots(slots)) {
        for (const [index, channel] of slots.entries()) {
            channelOrder.set(channel.network, index);
            const taken = new Set([
                ...(channel.held ?? []).map((hold) => hold.at),
                ...items
                    .filter((item) => item.post?.mine && item.post.network === channel.network)
                    .map((item) => item.at),
            ]);
            for (const at of channel.slots) {
                if (taken.has(at)) continue;
                taken.add(at);
                items.push({ at, network: channel.network });
            }
        }
    } else {
        const taken = new Set([
            ...held.map((hold) => hold.at),
            ...items.filter((item) => item.post?.mine).map((item) => item.at),
        ]);
        for (const at of slots) {
            if (taken.has(at)) continue;
            taken.add(at);
            items.push({ at });
        }
    }
    items.sort((left, right) => {
        if (left.at !== right.at) return left.at - right.at;
        if (left.post && !right.post) return -1;
        if (!left.post && right.post) return 1;
        if (!left.post && !right.post && left.network && right.network) {
            return (channelOrder.get(left.network) ?? 0) - (channelOrder.get(right.network) ?? 0);
        }
        return 0;
    });

    const localDay = new Intl.DateTimeFormat('sv-SE', {
        timeZone: zone,
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
    });
    const days: QueueDay<Post, Network>[] = [];
    for (const item of items) {
        const day = localDay.format(item.at * 1000);
        const last = days.at(-1);
        if (last?.day === day) last.items.push(item);
        else days.push({ day, items: [item] });
    }
    return days;
}
