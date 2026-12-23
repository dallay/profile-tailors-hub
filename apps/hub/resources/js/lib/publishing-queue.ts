type QueuedPost = { id: string; due_at: number | null };
export type QueueItem<Post extends QueuedPost> = { at: number; post?: Post };
export type QueueDay<Post extends QueuedPost> = { day: string; items: QueueItem<Post>[] };

// A posting slot that already holds a post is shown as that post, never as an open slot.
export function queueDays<Post extends QueuedPost>(posts: Post[], slots: number[], zone: string): QueueDay<Post>[] {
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
    const taken = new Set(items.map((item) => item.at));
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
