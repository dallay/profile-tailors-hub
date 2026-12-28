/** `mine`: written by the reader, so it sits in the reader's own queue. */
type QueuedPost = { id: string; due_at: number | null; mine: boolean };
export type QueueItem<Post extends QueuedPost> = { at: number; post?: Post };
export type QueueDay<Post extends QueuedPost> = { day: string; items: QueueItem<Post>[] };
/**
 * A slot of the reader's queue and how many pending posts hold it. `post` names the one holder
 * when there is exactly one and the reader may see it.
 */
export type Hold = { at: number; count: number; post: string | null };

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

// A posting slot that already holds one of the reader's posts is shown as that post, never as an
// open slot. Teammates' shared posts are listed too, but they are sent from their author's own
// queue, so they never take the reader's slots. `held` are the slots the server knows are taken,
// also by posts beyond the page that is shown.
export function queueDays<Post extends QueuedPost>(
    posts: Post[],
    slots: number[],
    zone: string,
    held: readonly Hold[] = [],
): QueueDay<Post>[] {
    const items: QueueItem<Post>[] = posts.flatMap((post) =>
        post.due_at === null
            ? []
            : [
                  {
                      at: post.due_at,
                      post,
                  },
              ],
    );
    const taken = new Set([
        ...held.map((hold) => hold.at),
        ...items.filter((item) => item.post?.mine).map((item) => item.at),
    ]);
    for (const at of slots) if (!taken.has(at)) items.push({ at });
    items.sort((left, right) => left.at - right.at);

    const localDay = new Intl.DateTimeFormat('sv-SE', {
        timeZone: zone,
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
    });
    const days: QueueDay<Post>[] = [];
    for (const item of items) {
        const day = localDay.format(item.at * 1000);
        const last = days.at(-1);
        if (last?.day === day) last.items.push(item);
        else days.push({ day, items: [item] });
    }
    return days;
}
