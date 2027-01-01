import assert from 'node:assert/strict';
import { test } from 'node:test';

const { nextFreeSlot, queueDays } = await import('../../resources/js/features/social/domain/queue.ts');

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
    const days = queueDays([], slots, 'UTC', [{ at: slots[0], count: 1, post: null }]);
    assert.deepEqual(
        days.flatMap((day) => day.items.map((item) => item.at)),
        [slots[1]],
    );
});

test('a slot two posts hold stays taken, and an edited post frees only a slot it holds alone', () => {
    const [first, second] = [at('2027-01-04T09:00:00Z'), at('2027-01-05T09:00:00Z')];
    // The server sends one row per slot: two posts share the first slot, so neither is named.
    const shared = [{ at: first, count: 2, post: null }];
    assert.equal(nextFreeSlot([first, second], shared), second);
    // Editing one of two posts that share a slot still leaves the other one there.
    assert.equal(nextFreeSlot([first, second], shared, 'a'), second);
    // A post holding a slot alone may keep it while it is edited.
    assert.equal(nextFreeSlot([first, second], [{ at: first, count: 1, post: 'a' }], 'a'), first);
    // A hidden post's hold cannot be set aside by any edit.
    assert.equal(nextFreeSlot([first, second], [{ at: first, count: 1, post: null }], 'a'), second);
    // A post the reader is not editing never frees anything.
    assert.equal(nextFreeSlot([first], [{ at: first, count: 1, post: 'a' }], 'z'), undefined);
    // However many posts share a slot, it is one row and still taken.
    assert.equal(nextFreeSlot([first, second], [{ at: first, count: 500, post: null }], 'a'), second);
});

test('queueDays merges per-channel open slots with per-channel holds and deterministic channel order', () => {
    const nine = at('2027-01-04T09:00:00Z');
    const ten = at('2027-01-04T10:00:00Z');
    const eleven = at('2027-01-04T11:00:00Z');

    const posts = [
        // Reader's LinkedIn post at 09:00 takes LinkedIn's slot, leaving Threads' 09:00 slot open.
        { id: 'li-post', network: 'linkedin', due_at: nine, mine: true },
        // Teammate's Threads post at 10:00 does not take the reader's Threads slot.
        { id: 'th-shared', network: 'threads', due_at: ten, mine: false },
    ];

    const days = queueDays(
        posts,
        [
            {
                network: 'linkedin',
                slots: [nine, ten, eleven],
                held: [{ at: eleven, count: 1, post: null }],
            },
            {
                network: 'threads',
                slots: [nine, ten, eleven],
                held: [],
            },
        ],
        'UTC',
    );

    assert.deepEqual(
        days.map(({ day, items }) => [
            day,
            items.map((item) => (item.post ? item.post.id : `open:${item.network}:${item.at}`)),
        ]),
        [
            [
                '2027-01-04',
                [
                    'li-post',
                    `open:threads:${nine}`,
                    'th-shared',
                    `open:linkedin:${ten}`,
                    `open:threads:${ten}`,
                    `open:threads:${eleven}`,
                ],
            ],
        ],
    );
});

test('hasActiveSchedule checks all channels in all-channels mode and the selected channel otherwise', async () => {
    const { hasActiveSchedule } = await import('../../resources/js/features/social/domain/composer.ts');
    const empty = { enabled: false, timeZone: 'UTC', slots: [] };
    const enabledNoSlots = { enabled: true, timeZone: 'UTC', slots: [] };
    const active = { enabled: true, timeZone: 'UTC', slots: [{ weekday: 1, localTime: '09:00' }] };

    assert.equal(
        hasActiveSchedule({ linkedin: { schedule: empty }, threads: { schedule: enabledNoSlots } }, 'all'),
        false,
    );
    assert.equal(hasActiveSchedule({ linkedin: { schedule: empty }, threads: { schedule: active } }, 'all'), true);
    assert.equal(
        hasActiveSchedule({ linkedin: { schedule: empty }, threads: { schedule: active } }, 'linkedin'),
        false,
    );
    assert.equal(hasActiveSchedule({ linkedin: { schedule: empty }, threads: { schedule: active } }, 'threads'), true);
});
