/**
 * The block document an issue body can be (docs/architecture/newsletter-structured-content.md).
 * The server validates and renders it; these helpers only shape it in the editor and point out
 * the mistakes the server would refuse, so the author can fix them before saving.
 */

export type Block =
    | { type: 'paragraph'; text: string }
    | { type: 'heading'; level: 2 | 3; text: string }
    | { type: 'list'; ordered: boolean; items: string[] }
    | { type: 'quote'; text: string }
    | { type: 'code'; text: string }
    | { type: 'divider' }
    | { type: 'image'; src: string; alt: string; caption?: string }
    | { type: 'link'; label: string; href: string }
    | { type: 'button'; label: string; href: string };

export type BlockType = Block['type'];
export type NewsletterDocument = { version: 1; blocks: Block[] };
export type BodyFormat = 'text' | 'blocks';

export const blockTypes: BlockType[] = [
    'paragraph',
    'heading',
    'list',
    'quote',
    'code',
    'divider',
    'image',
    'link',
    'button',
];
export const maxBlocks = 200;
export const maxListItems = 50;

export function emptyBlock(type: BlockType): Block {
    switch (type) {
        case 'heading':
            return { type, level: 2, text: '' };
        case 'list':
            return { type, ordered: false, items: [''] };
        case 'divider':
            return { type };
        case 'image':
            return { type, src: '', alt: '' };
        case 'link':
        case 'button':
            return { type, label: '', href: '' };
        default:
            return { type, text: '' };
    }
}

/**
 * Turns plain text into paragraphs, one per run of text between blank lines. Only the author's
 * explicit choice calls this, and nothing is saved until they save.
 */
export function textToDocument(text: string): NewsletterDocument {
    const paragraphs = text
        .replace(/\r\n?/g, '\n')
        .split(/\n(?:[ \t]*\n)+/)
        .map((paragraph) => paragraph.replace(/^\n+|\n+$/g, ''))
        .filter((paragraph) => paragraph.trim() !== '');
    return {
        version: 1,
        blocks: (paragraphs.length ? paragraphs : ['']).map((text) => ({ type: 'paragraph', text })),
    };
}

/** Why the server would refuse a block, if it would. */
export type BlockProblem = 'text' | 'alt' | 'image-url' | 'link-url' | 'label' | 'items';

/** A control character other than a line break or a tab, as the server counts them. */
function hasControlCharacter(text: string) {
    for (const character of text) {
        const code = character.codePointAt(0) ?? 0;
        if (character !== '\n' && character !== '\t' && (code < 0x20 || (code >= 0x7f && code <= 0x9f))) return true;
    }
    return false;
}

function isText(text: string) {
    return text.trim() !== '' && !hasControlCharacter(text);
}

function isLine(text: string) {
    return isText(text) && !text.includes('\n');
}

function isUrl(value: string, mail: boolean) {
    try {
        const url = new URL(value);
        if (url.protocol === 'https:') return url.hostname !== '';
        return mail && url.protocol === 'mailto:' && url.pathname !== '';
    } catch {
        return false;
    }
}

export function blockProblems(block: Block): BlockProblem[] {
    switch (block.type) {
        case 'paragraph':
        case 'quote':
        case 'code':
            return isText(block.text) ? [] : ['text'];
        case 'heading':
            return isLine(block.text) ? [] : ['text'];
        case 'list':
            return block.items.length >= 1 && block.items.length <= maxListItems && block.items.every(isLine)
                ? []
                : ['items'];
        case 'divider':
            return [];
        case 'image':
            return [
                ...(isUrl(block.src, false) ? [] : (['image-url'] as const)),
                ...(isLine(block.alt) ? [] : (['alt'] as const)),
            ];
        case 'link':
        case 'button':
            return [
                ...(isLine(block.label) ? [] : (['label'] as const)),
                ...(isUrl(block.href, true) ? [] : (['link-url'] as const)),
            ];
    }
}

export function isDocumentReady(document: NewsletterDocument) {
    return (
        document.blocks.length >= 1 &&
        document.blocks.length <= maxBlocks &&
        document.blocks.every((block) => blockProblems(block).length === 0)
    );
}

/** Two documents are the same when they would be saved the same. */
export function sameDocument(left: NewsletterDocument | undefined, right: NewsletterDocument | undefined) {
    return JSON.stringify(left ?? null) === JSON.stringify(right ?? null);
}

export function cloneDocument(document: NewsletterDocument): NewsletterDocument {
    return JSON.parse(JSON.stringify(document)) as NewsletterDocument;
}
