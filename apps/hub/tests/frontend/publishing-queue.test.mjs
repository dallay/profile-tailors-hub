import assert from 'node:assert/strict';
import { test } from 'node:test';

const { nextFreeSlot, queueDays } = await import('../../resources/js/lib/publishing-queue.ts');

const at = (value) => Date.parse(value) / 1000;

test('queue groups posts and open posting slots by local day in time order', () => {
    const posts = [
        { id: 'late', due_at: at('2026-12-23T18:00:00Z'), mine: true },
        { id: 'slot-taken', due_at: at('2026-12-22T09:00:00Z'), mine: true },
        { id: 'shared', due_at: at('2026-12-23T09:00:00Z'), mine: false },
        { id: 'unscheduled', due_at: null, mine: true },
    ];
    const slots = [at('2026-12-22T09:00:00Z'), at('2026-12-22T23:30:00Z'), at('2026-12-23T09:00:00Z')];

    const days = queueDays(posts, slots, 'Europe/Madrid');

    assert.deepEqual(
        days.map(({ day, items }) => [day, items.map((item) => (item.post ? item.post.id : `open ${item.at}`))]),
        [
            ['2026-12-22', ['slot-taken']],
            [
                '2026-12-23',
                [`open ${at('2026-12-22T23:30:00Z')}`, 'shared', `open ${at('2026-12-23T09:00:00Z')}`, 'late'],
            ],
        ],
    );
});

test("a teammate's shared post is listed but leaves the reader's slot open", () => {
    const slot = at('2026-12-22T09:00:00Z');
    const days = queueDays([{ id: 'teammate', due_at: slot, mine: false }], [slot], 'UTC');

    assert.deepEqual(
        days.map(({ items }) => items.map((item) => (item.post ? item.post.id : 'open'))),
        [['teammate', 'open']],
    );
});

test('queue is empty without posts or slots', () => {
    assert.deepEqual(queueDays([], [], 'UTC'), []);
});

test('a slot the server says is held stays closed even when its post is on another page', () => {
    const slots = [at('2027-01-04T09:00:00Z'), at('2027-01-05T09:00:00Z')];
    const days = queueDays([], slots, 'UTC', [{ at: slots[0], post: null }]);
    assert.deepEqual(
        days.flatMap((day) => day.items.map((item) => item.at)),
        [slots[1]],
    );
});

test('every hold on a slot counts, and an edited post sets aside only its own hold', () => {
    const [first, second] = [at('2027-01-04T09:00:00Z'), at('2027-01-05T09:00:00Z')];
    const twins = [
        { at: first, post: 'a' },
        { at: first, post: 'b' },
    ];
    assert.equal(nextFreeSlot([first, second], twins), second);
    // Editing one of two posts that share a slot still leaves the other one there.
    assert.equal(nextFreeSlot([first, second], twins, 'a'), second);
    // A post holding a slot alone may keep it while it is edited.
    assert.equal(nextFreeSlot([first, second], [{ at: first, post: 'a' }], 'a'), first);
    // A hidden post's hold cannot be set aside by any edit.
    assert.equal(nextFreeSlot([first, second], [{ at: first, post: null }], 'a'), second);
    // A post the reader is not editing never frees anything.
    assert.equal(nextFreeSlot([first], [{ at: first, post: 'a' }], 'z'), undefined);
});
