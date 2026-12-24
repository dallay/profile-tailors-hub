import assert from 'node:assert/strict';
import { test } from 'node:test';

const blocks = await import('../../resources/js/lib/newsletter-document.ts');
const memory = await import('../../resources/js/lib/newsletter-draft-memory.ts');

test('plain text becomes one paragraph per run between blank lines, only when asked', () => {
    assert.deepEqual(blocks.textToDocument('First line\nstill first\n\n  \nSecond\r\n\r\nThird'), {
        version: 1,
        blocks: [
            { type: 'paragraph', text: 'First line\nstill first' },
            { type: 'paragraph', text: 'Second' },
            { type: 'paragraph', text: 'Third' },
        ],
    });
    assert.deepEqual(blocks.textToDocument('   '), { version: 1, blocks: [{ type: 'paragraph', text: '' }] });
});

test('block problems mirror what the server refuses', () => {
    assert.deepEqual(blocks.blockProblems({ type: 'paragraph', text: 'Hi' }), []);
    assert.deepEqual(blocks.blockProblems({ type: 'paragraph', text: '  ' }), ['text']);
    assert.deepEqual(blocks.blockProblems({ type: 'paragraph', text: 'bell\u0007' }), ['text']);
    assert.deepEqual(blocks.blockProblems({ type: 'heading', level: 2, text: 'Two\nlines' }), ['text']);
    assert.deepEqual(blocks.blockProblems({ type: 'list', ordered: false, items: [] }), ['items']);
    assert.deepEqual(blocks.blockProblems({ type: 'image', src: 'http://example.test/a.png', alt: '' }), [
        'image-url',
        'alt',
    ]);
    assert.deepEqual(blocks.blockProblems({ type: 'link', label: 'Go', href: 'javascript:alert(1)' }), ['link-url']);
    assert.deepEqual(blocks.blockProblems({ type: 'button', label: 'Reply', href: 'mailto:editor@example.test' }), []);
    assert.equal(blocks.isDocumentReady({ version: 1, blocks: [] }), false);
    assert.equal(blocks.isDocumentReady(blocks.textToDocument('Ready')), true);
});

test('every block type starts empty and only the divider is ready as is', () => {
    for (const type of blocks.blockTypes) {
        const block = blocks.emptyBlock(type);
        assert.equal(block.type, type);
        assert.equal(blocks.blockProblems(block).length === 0, type === 'divider', type);
    }
});

test('unsaved changes compare a block draft with its saved document', () => {
    const document = blocks.textToDocument('Saved');
    const saved = {
        id: 'draft-1',
        state: 'draft',
        subject: 'Subject',
        body: 'Saved',
        body_format: 'blocks',
        body_document: document,
        revision: 2,
    };
    const draft = {
        ...memory.emptyDraft(),
        editing: saved,
        subject: 'Subject',
        format: 'blocks',
        document: blocks.cloneDocument(document),
        revision: 2,
    };
    assert.equal(memory.hasUnsavedChanges(draft), false);
    draft.document.blocks[0].text = 'Changed';
    assert.equal(memory.hasUnsavedChanges(draft), true);
    // Choosing blocks for a text issue is itself a change to save.
    const text = { ...saved, body_format: 'text', body_document: null };
    assert.equal(memory.hasUnsavedChanges({ ...draft, editing: text, document: blocks.textToDocument('Saved') }), true);
    assert.equal(memory.hasUnsavedChanges({ ...memory.emptyDraft(), format: 'blocks', document: document }), true);
});
