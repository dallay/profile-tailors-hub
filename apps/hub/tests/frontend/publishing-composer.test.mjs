import assert from 'node:assert/strict';
import { test } from 'node:test';

const { postText } = await import('../../resources/js/features/social/domain/composer.ts');

const threads = {
    network: 'threads',
    maxCharacters: 500,
    characterCount: 'unicode_scalar_values',
};

test('composer counts characters as the server does, not as UTF-16 units', () => {
    const emoji = '😀'.repeat(500);
    assert.equal(emoji.length, 1000);
    assert.deepEqual(postText(emoji, threads), { count: 500, max: 500, empty: false, over: false });
    assert.deepEqual(postText('😀'.repeat(501), threads), { count: 501, max: 500, empty: false, over: true });
});

test('composer ignores surrounding whitespace the server trims', () => {
    assert.deepEqual(postText(`  ${'a'.repeat(500)}\n\n`, threads), {
        count: 500,
        max: 500,
        empty: false,
        over: false,
    });
    assert.deepEqual(postText(' \n\t ', threads), { count: 0, max: 500, empty: true, over: false });
});

test('publish now asks for confirmation only when it creates a public post', async () => {
    const { confirmsBeforePublishing } = await import('../../resources/js/features/social/domain/composer.ts');
    assert.equal(confirmsBeforePublishing('live'), true);
    for (const target of ['simulated', 'wiremock', null]) {
        assert.equal(confirmsBeforePublishing(target), false);
    }
});

const linkedin = {
    network: 'linkedin',
    maxCharacters: 3000,
    characterCount: 'unicode_scalar_values',
};

const capabilities = { linkedin, threads };

test('evaluateChannels flags Threads over 500 chars while LinkedIn stays valid, and respects per-channel override', async () => {
    const { effectiveChannelBody, evaluateChannels } =
        await import('../../resources/js/features/social/domain/composer.ts');
    const shared = 'a'.repeat(600);

    const withoutOverride = evaluateChannels(['linkedin', 'threads'], shared, {}, capabilities);
    assert.equal(withoutOverride[0].network, 'linkedin');
    assert.equal(withoutOverride[0].customized, false);
    assert.equal(withoutOverride[0].status.over, false);
    assert.equal(withoutOverride[1].network, 'threads');
    assert.equal(withoutOverride[1].customized, false);
    assert.equal(withoutOverride[1].status.over, true);
    assert.equal(withoutOverride[1].status.count, 600);

    const overrides = { threads: 'Short Threads summary' };
    assert.equal(effectiveChannelBody(shared, overrides, 'linkedin'), shared);
    assert.equal(effectiveChannelBody(shared, overrides, 'threads'), 'Short Threads summary');

    const withOverride = evaluateChannels(['linkedin', 'threads'], shared, overrides, capabilities);
    assert.equal(withOverride[0].body, shared);
    assert.equal(withOverride[0].customized, false);
    assert.equal(withOverride[0].status.over, false);
    assert.equal(withOverride[1].body, 'Short Threads summary');
    assert.equal(withOverride[1].customized, true);
    assert.equal(withOverride[1].status.over, false);
});

test('partial channel readiness identifies disconnected, unqueueable, and live-confirmation channels', async () => {
    const { anyChannelConfirmsPublish, disconnectedChannels, unqueueableChannels } =
        await import('../../resources/js/features/social/domain/composer.ts');
    const channels = {
        linkedin: {
            connected: true,
            deliveryTarget: 'simulated',
            upcomingSlots: [1000, 2000],
            heldSlots: [{ at: 1000, count: 1, post: 'post-1' }],
        },
        threads: {
            connected: false,
            deliveryTarget: 'live',
            upcomingSlots: [3000],
            heldSlots: [{ at: 3000, count: 1, post: 'post-2' }],
        },
    };

    assert.deepEqual(disconnectedChannels(['linkedin', 'threads'], channels), ['threads']);
    assert.deepEqual(disconnectedChannels(['linkedin'], channels), []);
    assert.deepEqual(unqueueableChannels(['linkedin', 'threads'], channels), ['threads']);
    assert.deepEqual(unqueueableChannels(['linkedin', 'threads'], channels, 'post-2'), []);
    assert.equal(anyChannelConfirmsPublish(['linkedin'], channels), false);
    assert.equal(anyChannelConfirmsPublish(['linkedin', 'threads'], channels), true);
});

test('formatBatchErrors formats per-channel and general batch validation errors', async () => {
    const { formatBatchErrors } = await import('../../resources/js/features/social/domain/composer.ts');
    assert.equal(
        formatBatchErrors({
            errors: {
                linkedin: ['Connect LinkedIn before publishing.'],
                threads: ['Post body exceeds 500 characters.'],
            },
        }),
        'LinkedIn: Connect LinkedIn before publishing. Threads: Post body exceeds 500 characters.',
    );
    assert.equal(
        formatBatchErrors({ errors: { channels: ['Select at least one channel.'] } }),
        'Select at least one channel.',
    );
    assert.equal(formatBatchErrors(null), null);
});

test('networks come from the server map, and only set-up, unconnected ones are offered for connecting', async () => {
    const { channelNetworks, connectedNetworks, connectableNetworks, channelDisplayName } = await import(
        '../../resources/js/features/social/domain/composer.ts'
    );
    const channel = (connected, driver) => ({ connected, driver });
    const channels = {
        linkedin: channel(true, 'live'),
        threads: channel(false, 'disabled'),
        bluesky: channel(false, 'live'),
    };
    assert.deepEqual(channelNetworks(channels), ['linkedin', 'threads', 'bluesky']);
    assert.deepEqual(connectedNetworks(channels), ['linkedin']);
    // Threads is not set up on this server, so nobody is offered to connect it.
    assert.deepEqual(connectableNetworks(channels), ['bluesky']);
    // A network the client has no name for still reads as a word.
    assert.equal(channelDisplayName('bluesky'), 'Bluesky');
    assert.equal(channelDisplayName('linkedin'), 'LinkedIn');
});
