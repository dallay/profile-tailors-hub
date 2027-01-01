import assert from 'node:assert/strict';
import { test } from 'node:test';

const { postText } = await import('../../resources/js/modules/social/domain/composer.ts');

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
    const { confirmsBeforePublishing } = await import('../../resources/js/modules/social/domain/composer.ts');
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

test('each channel is measured on its own text and images, and a draft of its own overrides the shared post', async () => {
    const { effectiveChannelBody, evaluateChannels } =
        await import('../../resources/js/modules/social/domain/composer.ts');
    const caps = { linkedin: { ...linkedin, maxMedia: 20 }, threads: { ...threads, maxMedia: 2 } };
    const shared = { body: 'a'.repeat(600), mediaIds: ['m1', 'm2', 'm3'] };

    const sharedOnly = evaluateChannels(['linkedin', 'threads'], shared, {}, caps);
    assert.deepEqual(
        sharedOnly.map(({ network, customized, status, media }) => [network, customized, status.over, media]),
        [
            ['linkedin', false, false, { count: 3, max: 20, over: false }],
            ['threads', false, true, { count: 3, max: 2, over: true }],
        ],
    );

    // Threads gets its own shorter text and fewer images; LinkedIn keeps the shared post.
    const drafts = { threads: { body: 'Short Threads summary', mediaIds: ['m1'] } };
    assert.equal(effectiveChannelBody(shared.body, drafts, 'linkedin'), shared.body);
    assert.equal(effectiveChannelBody(shared.body, drafts, 'threads'), 'Short Threads summary');
    const [linkedinPost, threadsPost] = evaluateChannels(['linkedin', 'threads'], shared, drafts, caps);
    assert.deepEqual(linkedinPost.mediaIds, ['m1', 'm2', 'm3']);
    assert.equal(linkedinPost.customized, false);
    assert.equal(threadsPost.body, 'Short Threads summary');
    assert.deepEqual(threadsPost.mediaIds, ['m1']);
    assert.equal(threadsPost.customized, true);
    assert.equal(threadsPost.status.over, false);
    assert.equal(threadsPost.media.over, false);

    // A channel can drop every image while keeping the shared text.
    const [, textOnly] = evaluateChannels(['linkedin', 'threads'], shared, { threads: { mediaIds: [] } }, caps);
    assert.equal(textOnly.body, shared.body);
    assert.deepEqual(textOnly.mediaIds, []);
    assert.equal(textOnly.customized, true);
});

test('partial channel readiness identifies disconnected, unqueueable, and live-confirmation channels', async () => {
    const { anyChannelConfirmsPublish, disconnectedChannels, unqueueableChannels } =
        await import('../../resources/js/modules/social/domain/composer.ts');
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
    const { formatBatchErrors } = await import('../../resources/js/modules/social/domain/composer.ts');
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
    const { channelNetworks, connectedNetworks, connectableNetworks, channelDisplayName } =
        await import('../../resources/js/modules/social/domain/composer.ts');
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

test('a new post starts on every channel it can, unless it was started from one chosen channel', async () => {
    const { defaultChannels } = await import('../../resources/js/modules/social/domain/composer.ts');
    assert.deepEqual(defaultChannels(['linkedin', 'threads'], null), ['linkedin', 'threads']);
    assert.deepEqual(defaultChannels(['linkedin', 'threads'], 'all'), ['linkedin', 'threads']);
    assert.deepEqual(defaultChannels(['linkedin', 'threads'], 'threads'), ['threads']);
    // A channel that cannot take the post yet does not narrow the choice to nothing.
    assert.deepEqual(defaultChannels(['linkedin'], 'threads'), ['linkedin']);
});

test('composer separates savable drafts from sendable deliveries across over-limit channels and active uploads', async () => {
    const { canSaveComposer, canSendComposer, evaluateChannels } =
        await import('../../resources/js/modules/social/domain/composer.ts');
    const caps = { linkedin: { ...linkedin, maxMedia: 20 }, threads: { ...threads, maxMedia: 2 } };

    // Over-limit text and media on Threads still allow saving as a draft/idea, but block delivery.
    const overLimit = evaluateChannels(
        ['linkedin', 'threads'],
        { body: 'a'.repeat(600), mediaIds: ['m1', 'm2', 'm3'] },
        {},
        caps,
    );
    assert.equal(canSaveComposer(overLimit, 0), true);
    assert.equal(canSendComposer(overLimit, 0), false);

    // Active uploads block both saving and sending.
    assert.equal(canSaveComposer(overLimit, 1), false);
    assert.equal(canSendComposer(overLimit, 1), false);

    // Empty text on any channel or no selected channels blocks both saving and sending.
    const emptyChannel = evaluateChannels(
        ['linkedin', 'threads'],
        { body: 'Shared body', mediaIds: [] },
        { threads: { body: '   ' } },
        caps,
    );
    assert.equal(canSaveComposer(emptyChannel, 0), false);
    assert.equal(canSendComposer(emptyChannel, 0), false);
    assert.equal(canSaveComposer([], 0), false);
    assert.equal(canSendComposer([], 0), false);

    // Compliant channels allow both saving and sending.
    const compliant = evaluateChannels(
        ['linkedin', 'threads'],
        { body: 'Short shared update', mediaIds: ['m1'] },
        {},
        caps,
    );
    assert.equal(canSaveComposer(compliant, 0), true);
    assert.equal(canSendComposer(compliant, 0), true);
});

test('composer UI templates surface Step 1 inline limits, Step 2 folded-row badges, separate save state, and preview counts', async () => {
    const { readFileSync } = await import('node:fs');
    const { parse } = await import('@vue/compiler-sfc');
    const readVue = (relativePath) => {
        const content = readFileSync(new URL(relativePath, import.meta.url), 'utf8');
        assert.deepEqual(parse(content).errors, []);
        return content;
    };

    const dialog = readVue('../../resources/js/modules/social/presentation/components/PostComposerDialog.vue');
    assert.match(dialog, /:evaluations="multiChannel \? channelEvaluations : undefined"/);

    const editor = readVue('../../resources/js/modules/social/presentation/components/ComposerEditor.vue');
    assert.match(editor, /evaluations\?: ChannelEvaluation\[\];/);
    assert.match(
        editor,
        /hasError && 'border-destructive focus-within:border-destructive focus-within:ring-destructive\/20'/,
    );
    assert.match(editor, /:aria-describedby="hasCounter \? countId : undefined"/);
    assert.match(editor, /:aria-invalid="hasError \|\| undefined"/);
    assert.match(editor, /v-for="item in evaluations"/);
    assert.match(editor, /v-for="item in mediaOverEvaluations"/);

    const footer = readVue('../../resources/js/modules/social/presentation/components/ComposerFooter.vue');
    assert.match(footer, /:disabled="busy \|\| unsavable"[\s\S]*?@click="submit\('idea'\)"/);
    assert.match(footer, /:disabled="busy \|\| unsavable"[\s\S]*?@click="submit\('save'\)"/);
    assert.match(footer, /:disabled="primaryDisabled"[\s\S]*?@click="runPrimary"/);

    const summary = readVue('../../resources/js/modules/social/presentation/components/ComposerChannelSummary.vue');
    assert.match(summary, /v-if="evaluation\.status\.empty" variant="destructive"/);
    assert.match(summary, /v-else-if="evaluation\.status\.over"[^>]*variant="destructive"/);
    assert.match(summary, /v-if="evaluation\.media\.over"[^>]*variant="destructive"/);

    const preview = readVue('../../resources/js/modules/social/presentation/components/PostPreview.vue');
    assert.match(preview, /\{\{ evaluation\.status\.count \}\} \/ \{\{ evaluation\.status\.max \}\}/);
});

test('connectionTarget resolves per-channel driver and deliveryTarget and rejects network-less calls in all-channels mode', async () => {
    const { connectionTarget } = await import('../../resources/js/modules/social/domain/composer.ts');
    const channels = {
        linkedin: { driver: 'simulated', deliveryTarget: 'simulated' },
        threads: { driver: 'live', deliveryTarget: 'live' },
    };

    assert.deepEqual(connectionTarget('all', channels, 'threads'), {
        network: 'threads',
        driver: 'live',
        deliveryTarget: 'live',
    });
    assert.deepEqual(connectionTarget('all', channels, 'linkedin'), {
        network: 'linkedin',
        driver: 'simulated',
        deliveryTarget: 'simulated',
    });
    assert.deepEqual(connectionTarget('threads', channels), {
        network: 'threads',
        driver: 'live',
        deliveryTarget: 'live',
    });
    assert.throws(() => connectionTarget('all', channels), /explicit channel/i);
});
