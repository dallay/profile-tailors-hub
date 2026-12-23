/** What the server says a network accepts; see `domain::Capability`. */
export type PublishingCapability = {
    network: 'linkedin' | 'threads';
    maxCharacters: number;
    characterCount: 'unicode_scalar_values';
    maxMedia?: number;
    mediaTypes?: string[];
    maxMediaBytes?: number;
    maxMediaPixels?: number;
};

export type PostTextStatus = { count: number; max: number; empty: boolean; over: boolean };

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

/** Only a live delivery target creates a public post, so only that path asks before sending. */
export function confirmsBeforePublishing(target: 'live' | 'wiremock' | 'simulated' | null): boolean {
    return target === 'live';
}
