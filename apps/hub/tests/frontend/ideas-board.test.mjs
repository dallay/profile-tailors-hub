import assert from 'node:assert/strict';
import { test } from 'node:test';

const { columns, dropIndex, moveIdea, placementBefore, stepBefore } =
    await import('../../resources/js/features/ideas/domain/board.ts');

const idea = (id, groupId, tagIds = []) => ({ id, groupId, tagIds });
const ids = (list) => list.map((item) => item.id);

const board = {
    groups: [
        { id: 'todo', name: null, preset: 'todo' },
        { id: 'done', name: 'Shipped', preset: 'done' },
    ],
    ideas: [idea('a', null, ['kotlin']), idea('b', 'todo', ['kotlin', 'java']), idea('c', 'todo'), idea('d', 'gone')],
};

test('the board opens with Unassigned, then every group in order', () => {
    const shown = columns(board);
    assert.deepEqual(
        shown.map((column) => column.group?.id ?? null),
        [null, 'todo', 'done'],
    );
    assert.deepEqual(ids(shown[1].ideas), ['b', 'c']);
    assert.deepEqual(ids(shown[2].ideas), []);
});

test('an idea whose group is gone waits in Unassigned', () => {
    assert.deepEqual(ids(columns(board)[0].ideas), ['a', 'd']);
});

test('chosen tags keep only the ideas that carry all of them', () => {
    assert.deepEqual(ids(columns(board, ['kotlin'])[0].ideas), ['a']);
    assert.deepEqual(ids(columns(board, ['kotlin', 'java'])[1].ideas), ['b']);
    assert.deepEqual(ids(columns(board, ['kotlin', 'java'])[0].ideas), []);
});

test('a drop names the idea it lands before, or the end of the column', () => {
    const column = [{ id: 'b' }, { id: 'c' }, { id: 'e' }];
    assert.equal(placementBefore(column, 'x', 0), 'b');
    assert.equal(placementBefore(column, 'b', 1), 'e', 'the dragged idea does not count');
    assert.equal(placementBefore(column, 'x', 3), null);
});

test('a move shows at once where it lands', () => {
    assert.deepEqual(
        moveIdea(board.ideas, 'c', 'todo', 'b').map(({ id, groupId }) => `${id}:${groupId}`),
        ['a:null', 'c:todo', 'b:todo', 'd:gone'],
    );
    assert.deepEqual(
        moveIdea(board.ideas, 'a', 'todo', null).map(({ id, groupId }) => `${id}:${groupId}`),
        ['b:todo', 'c:todo', 'a:todo', 'd:gone'],
    );
    assert.deepEqual(
        moveIdea(board.ideas, 'a', 'done', null).map(({ id, groupId }) => `${id}:${groupId}`),
        ['b:todo', 'c:todo', 'd:gone', 'a:done'],
    );
    assert.deepEqual(moveIdea(board.ideas, 'b', 'todo', 'b'), board.ideas);
});

test('a drop lands by the pointer height wherever it is, over a card, a gap or the empty end', () => {
    const middles = [50, 150, 250];
    assert.equal(dropIndex(middles, 10), 0);
    assert.equal(dropIndex(middles, 100), 1);
    assert.equal(dropIndex(middles, 400), 3);
    assert.equal(dropIndex([], 400), 0);
});

test('keyboard steps move one place within the column, and not past its ends', () => {
    const column = [{ id: 'a' }, { id: 'b' }, { id: 'c' }];
    assert.deepEqual(stepBefore(column, 1, -1), { before: 'a' });
    assert.deepEqual(stepBefore(column, 0, 1), { before: 'c' });
    assert.deepEqual(stepBefore(column, 1, 1), { before: null });
    assert.equal(stepBefore(column, 0, -1), null);
    assert.equal(stepBefore(column, 2, 1), null);
});

test('a truncated board allows anchored steps but cannot step down to an unknown end', () => {
    const column = [{ id: 'a' }, { id: 'b' }, { id: 'c' }];
    assert.deepEqual(stepBefore(column, 1, -1, true), { before: 'a' });
    assert.deepEqual(stepBefore(column, 0, 1, true), { before: 'c' });
    assert.equal(stepBefore(column, 1, 1, true), null);
});
