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
    const paragraphs = paragraphsOf(text);
    return {
        version: 1,
        blocks: (paragraphs.length ? paragraphs : ['']).map((text) => ({ type: 'paragraph', text })),
    };
}

/** Whether the text converts into no more blocks than a document holds; nothing is ever cut. */
export function fitsInBlocks(text: string) {
    return paragraphsOf(text).length <= maxBlocks;
}

function paragraphsOf(text: string): string[] {
    const paragraphs: string[] = [];
    let lines: string[] = [];
    for (const line of text.replace(/\r\n?/g, '\n').split('\n')) {
        if (line.trim() !== '') {
            lines.push(line);
        } else if (lines.length) {
            paragraphs.push(lines.join('\n'));
            lines = [];
        }
    }
    if (lines.length) paragraphs.push(lines.join('\n'));
    return paragraphs;
}

/** Why the server would refuse a block, if it would. */
export type BlockProblem = 'text' | 'alt' | 'caption' | 'image-url' | 'link-url' | 'url-length' | 'label' | 'items';

const maxLabel = 200;
const maxUrlBytes = 2048;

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

/** Unicode code points, which is what the server counts (Rust `chars`), not UTF-16 units. */
function codePoints(text: string) {
    let count = 0;
    for (const _ of text) count += 1;
    return count;
}

/** A one-line label of up to 200 characters, as the server counts them. */
function isLabel(text: string) {
    return isLine(text) && codePoints(text) <= maxLabel;
}

function isUrl(value: string, mail: boolean) {
    if (/\s/.test(value) || hasControlCharacter(value)) return false;
    try {
        const url = new URL(value);
        if (url.protocol === 'https:') return url.hostname !== '';
        return mail && url.protocol === 'mailto:' && url.pathname !== '';
    } catch {
        return false;
    }
}

/** The server limits an address to 2,048 UTF-8 bytes, which a field's character limit can miss. */
function urlProblems(value: string, mail: boolean, invalid: BlockProblem): BlockProblem[] {
    if (new TextEncoder().encode(value).byteLength > maxUrlBytes) return ['url-length'];
    return isUrl(value, mail) ? [] : [invalid];
}

function problemsWhen(...checks: [boolean, BlockProblem][]): BlockProblem[] {
    return checks.filter(([valid]) => !valid).map(([, problem]) => problem);
}

function isListValid(items: string[]) {
    return items.length >= 1 && items.length <= maxListItems && items.every(isLine);
}

export function blockProblems(block: Block): BlockProblem[] {
    switch (block.type) {
        case 'paragraph':
        case 'quote':
        case 'code':
            return problemsWhen([isText(block.text), 'text']);
        case 'heading':
            return problemsWhen([isLabel(block.text), 'text']);
        case 'list':
            return problemsWhen([isListValid(block.items), 'items']);
        case 'divider':
            return [];
        case 'image':
            return [
                ...urlProblems(block.src, false, 'image-url'),
                ...problemsWhen(
                    [isLabel(block.alt), 'alt'],
                    [block.caption === undefined || isLabel(block.caption), 'caption'],
                ),
            ];
        case 'link':
        case 'button':
            return [...problemsWhen([isLabel(block.label), 'label']), ...urlProblems(block.href, true, 'link-url')];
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
    // Not structuredClone: a document from page props can be a reactive proxy, which it rejects.
    return JSON.parse(JSON.stringify(document)) as NewsletterDocument;
}
