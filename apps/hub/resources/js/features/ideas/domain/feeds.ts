/** A feed the workspace follows, as the feeds page receives it. */
export type Feed = {
    id: string;
    title: string;
    url: string;
    siteUrl: string | null;
    fetchedAt: number | null;
    /** Why the last read failed; the page translates the code. */
    error: FeedError | null;
    canDelete: boolean;
};

export type FeedError = 'blocked' | 'unreachable' | 'status' | 'too_large' | 'not_a_feed';

/** An article read from a feed. Text is plain; links are http or https. */
export type FeedItem = {
    id: string;
    feedId: string;
    feedTitle: string;
    title: string;
    url: string | null;
    summary: string;
    imageUrl: string | null;
    author: string | null;
    publishedAt: number;
};

export type FeedReading = {
    feeds: Feed[];
    items: FeedItem[];
    selected: string | null;
    refreshedAt: number | null;
};

const units: [Intl.RelativeTimeFormatUnit, number][] = [
    ['year', 365 * 24 * 3600],
    ['month', 30 * 24 * 3600],
    ['week', 7 * 24 * 3600],
    ['day', 24 * 3600],
    ['hour', 3600],
    ['minute', 60],
];

/** "5 minutes ago", "yesterday": how long before `now` a moment was, both in Unix seconds. */
export function timeAgo(seconds: number, now: number, locale: string): string {
    const format = new Intl.RelativeTimeFormat(locale, { numeric: 'auto' });
    const elapsed = Math.max(0, now - seconds);
    for (const [unit, size] of units) {
        if (elapsed >= size) return format.format(-Math.floor(elapsed / size), unit);
    }
    return format.format(0, 'second');
}

/** The host a link points at, for a short source label. */
export function hostOf(url: string | null): string | null {
    if (!url) return null;
    try {
        return new URL(url).host.replace(/^www\./, '');
    } catch {
        return null;
    }
}
