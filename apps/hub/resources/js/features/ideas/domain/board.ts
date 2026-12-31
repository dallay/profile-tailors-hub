/** The board as the server sends it: every column, the ideas the reader may see, and the tags. */
export type IdeaBoard = {
    groups: IdeaGroup[];
    ideas: IdeaCard[];
    tags: IdeaTag[];
    /** Whether the server left ideas out because the board was too long. */
    truncated: boolean;
};

export type GroupPreset = 'todo' | 'in_progress' | 'done';

export type IdeaGroup = {
    id: string;
    /** Null for a starting group nobody renamed: `preset` names it in the reader's language. */
    name: string | null;
    preset: GroupPreset | null;
    canDelete: boolean;
};

export type IdeaCard = {
    id: string;
    title: string;
    excerpt: string;
    groupId: string | null;
    revision: number;
    visibility: 'private' | 'workspace';
    sourceUrl: string | null;
    updatedAt: number;
    author: string;
    tagIds: string[];
    mediaIds: string[];
    mine: boolean;
    canDelete: boolean;
};

export type TagColor = 'gray' | 'red' | 'orange' | 'amber' | 'green' | 'teal' | 'blue' | 'violet' | 'pink';

/** A tag's tinted fill, with text dark enough for contrast in both themes. */
export const tagTones: Record<TagColor, string> = {
    gray: 'bg-muted text-foreground',
    red: 'bg-red-500/15 text-red-800 dark:text-red-200',
    orange: 'bg-orange-500/15 text-orange-800 dark:text-orange-200',
    amber: 'bg-amber-500/20 text-amber-900 dark:text-amber-100',
    green: 'bg-green-500/15 text-green-800 dark:text-green-200',
    teal: 'bg-teal-500/15 text-teal-800 dark:text-teal-200',
    blue: 'bg-blue-500/15 text-blue-800 dark:text-blue-200',
    violet: 'bg-violet-500/15 text-violet-800 dark:text-violet-200',
    pink: 'bg-pink-500/15 text-pink-800 dark:text-pink-200',
};

export const tagColors: readonly TagColor[] = [
    'gray',
    'red',
    'orange',
    'amber',
    'green',
    'teal',
    'blue',
    'violet',
    'pink',
];

export type IdeaTag = { id: string; name: string; color: TagColor; canDelete: boolean };

/** A column of the board. Unassigned has no group: it holds every idea without one. */
export type Column = { group: IdeaGroup | null; ideas: IdeaCard[] };

/**
 * The board's columns in order, Unassigned first, each with its ideas in the server's order. With
 * tags chosen, a column keeps only the ideas that carry every one of them.
 */
export function columns(board: Pick<IdeaBoard, 'groups' | 'ideas'>, tags: readonly string[] = []): Column[] {
    const shown = board.ideas.filter((idea) => tags.every((tag) => idea.tagIds.includes(tag)));
    const known = new Set(board.groups.map((group) => group.id));
    const of = (group: string | null) =>
        shown.filter((idea) =>
            group === null ? idea.groupId === null || !known.has(idea.groupId) : idea.groupId === group,
        );
    return [{ group: null, ideas: of(null) }, ...board.groups.map((group) => ({ group, ideas: of(group.id) }))];
}

/**
 * Where a drop at height `y` lands in a column: the number of cards whose middle is above it.
 * The same answer wherever the pointer is, over a card, a gap or the empty end of the column.
 */
export function dropIndex(middles: readonly number[], y: number): number {
    return middles.filter((middle) => middle < y).length;
}

/**
 * The `before` of a one-step move within a column, for keyboard ordering: up goes before the
 * previous idea, down before the one after next (or to a known end). Null when it cannot move that way.
 */
export function stepBefore(
    column: readonly Pick<IdeaCard, 'id'>[],
    index: number,
    step: -1 | 1,
    truncated = false,
): { before: string | null } | null {
    if (step === -1) return index > 0 ? { before: column[index - 1].id } : null;
    if (index >= column.length - 1) return null;
    const before = column[index + 2]?.id ?? null;
    return before === null && truncated ? null : { before };
}

/**
 * Where a dragged idea lands, as the server's placement takes it: the idea it goes right before,
 * or null for the end of the column. `index` counts the column's ideas without the dragged one.
 */
export function placementBefore(
    column: readonly Pick<IdeaCard, 'id'>[],
    dragged: string,
    index: number,
): string | null {
    const others = column.filter((idea) => idea.id !== dragged);
    return others[index]?.id ?? null;
}

/**
 * The column after a move, shown at once while the server saves it. Moving onto itself changes
 * nothing.
 */
export function moveIdea(
    ideas: readonly IdeaCard[],
    id: string,
    groupId: string | null,
    before: string | null,
): IdeaCard[] {
    const moving = ideas.find((idea) => idea.id === id);
    if (!moving || before === id) return [...ideas];
    const rest = ideas.filter((idea) => idea.id !== id);
    const moved = { ...moving, groupId };
    const at = before === null ? -1 : rest.findIndex((idea) => idea.id === before);
    if (at >= 0) return [...rest.slice(0, at), moved, ...rest.slice(at)];
    // The end of a column comes after its last idea, wherever that sits in the list.
    let last = -1;
    rest.forEach((idea, index) => {
        if (idea.groupId === groupId) last = index;
    });
    return last < 0 ? [...rest, moved] : [...rest.slice(0, last + 1), moved, ...rest.slice(last + 1)];
}

/** A new idea's starting text, link and image, such as an article saved from a feed. */
export type IdeaDraft = {
    title: string;
    body: string;
    sourceUrl: string | null;
    /** Copies the source's image into the media library; null when there is none to copy. */
    image: (() => Promise<string | null>) | null;
};
