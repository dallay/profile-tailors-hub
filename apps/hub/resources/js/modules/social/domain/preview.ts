/** The profile a post goes out as, as a network shows it above the post. */
export type PreviewAuthor = {
    name: string;
    avatarUrl?: string | null;
    /** The @-handle networks such as Threads show; derived from the name when the provider sent none. */
    handle: string;
};

/**
 * What every network's preview receives. A network's preview lives in
 * `components/previews/<Network>Preview.vue` and is picked by the network's key, so adding a
 * network means adding its file; a network without one falls back to a plain preview.
 */
export type PreviewThreadItem = {
    body: string;
    images: string[];
};

export type PostPreviewProps = {
    network: string;
    author: PreviewAuthor;
    body: string;
    images: string[];
    /** Ordered items when previewing a multi-post Threads chain. */
    threadItems?: PreviewThreadItem[];
    /** When it will go out, already formatted; empty means "now". */
    when?: string;
};

export function previewAuthor(name: string, avatarUrl?: string | null): PreviewAuthor {
    const handle = name
        .normalize('NFKD')
        .replace(/[\u0300-\u036f]/g, '')
        .toLowerCase()
        .replace(/[^a-z0-9._]+/g, '');
    return { name, avatarUrl: avatarUrl ?? null, handle: handle || 'profile' };
}

export function initials(name: string): string {
    return name
        .split(/\s+/)
        .filter(Boolean)
        .slice(0, 2)
        .map((word) => word[0]?.toUpperCase())
        .join('');
}

/**
 * Cuts a post where a feed folds it behind "…more": after `characters`, or after `lines` line
 * breaks, whichever comes first. Characters are counted as the server counts them.
 */
export function foldText(text: string, { characters, lines }: { characters: number; lines: number }) {
    const trimmed = text.trim();
    const kept = trimmed.split('\n').slice(0, lines).join('\n');
    const chars = Array.from(kept);
    const cut = chars.length > characters ? chars.slice(0, characters).join('').trimEnd() : kept.trimEnd();
    return { text: cut, folded: cut.length < trimmed.length };
}

/** The network key a preview file serves: `previews/LinkedinPreview.vue` serves `linkedin`. */
export function previewNetwork(path: string): string {
    const file = path.split('/').pop() ?? '';
    return file.replace(/Preview\.vue$/, '').toLowerCase();
}
