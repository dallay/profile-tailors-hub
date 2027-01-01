import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

function readSource(relativePath) {
    return readFileSync(new URL(relativePath, import.meta.url), 'utf8');
}

test('Preferences view provides a ChannelMap channel selector and syncs form state on channel change', () => {
    const publishing = readSource('../../resources/js/modules/social/presentation/pages/Publishing.vue');
    const preferences = readSource(
        '../../resources/js/modules/social/presentation/components/PublishingPreferences.vue',
    );

    assert.match(publishing, /const availableChannels = computed\(\(\) => channelNetworks\(props\.channels\)\);/);
    assert.match(
        publishing,
        /<SegmentedControl[\s\S]*?:label="t\('social\.preferences\.channel'\)"[\s\S]*?:options="preferencesChannelOptions"/,
    );
    assert.match(
        publishing,
        /:key="JSON\.stringify\(\[activeWorkspace\.id, preferencesNetwork, channels\[preferencesNetwork\]\.account\]\)"/,
    );
    assert.match(publishing, /:schedule="channels\[preferencesNetwork\]\.schedule"/);

    assert.match(preferences, /const networkName = computed\(\(\) => channelDisplayName\(props\.network\)\);/);
    assert.match(preferences, /t\('social\.preferences\.title', \{ network: networkName \}\)/);
    assert.match(preferences, /t\('social\.preferences\.intro', \{ network: networkName \}\)/);
    assert.match(preferences, /t\('social\.preferences\.enableHelp', \{ network: networkName \}\)/);
    assert.match(preferences, /watch\(\s*\(\) => \[props\.network, props\.schedule\]/);
});

test('All-channels Queue computes scheduleEnabled from ChannelMap, merges channel slots, and hides slots on paged pages', () => {
    const publishing = readSource('../../resources/js/modules/social/presentation/pages/Publishing.vue');
    const queue = readSource('../../resources/js/modules/social/presentation/components/PublishingQueue.vue');
    const composer = readSource('../../resources/js/modules/social/application/usePostComposer.ts');

    assert.match(publishing, /hasActiveSchedule\(props\.channels, 'all'\)/);
    assert.match(publishing, /if \(props\.prevCursor\) return \[\];/);
    assert.match(publishing, /slots: props\.channels\[network\]\.upcomingSlots/);
    assert.match(publishing, /held: props\.channels\[network\]\.heldSlots/);

    assert.match(queue, /`slot-\$\{item\.network \?\? 'default'\}-\$\{item\.at\}`/);
    assert.match(queue, /social\.queue\.newChannelPostFor/);
    assert.match(queue, /social\.queue\.newForChannel/);
    assert.match(queue, /emit\('create', wallTime\(item\.at, zone\), item\.network\)/);

    assert.match(composer, /function createAtLocalTime\(value: string, network\?: PublishingChannelKey\)/);
    assert.match(composer, /if \(network\) selectedChannels\.value = \[network\];/);
});

test('All-channels Header and PostListPanel expose per-channel connect actions wired to connect(network)', () => {
    const publishing = readSource('../../resources/js/modules/social/presentation/pages/Publishing.vue');
    const header = readSource('../../resources/js/modules/social/presentation/components/PublishingHeader.vue');
    const listPanel = readSource('../../resources/js/modules/social/presentation/components/PostListPanel.vue');
    const composer = readSource('../../resources/js/modules/social/application/usePostComposer.ts');

    assert.match(header, /connectableNetworks\(props\.channels\)/);
    assert.match(header, /t\('social\.channelSettings\.connected'/);
    assert.match(header, /emit\('connect', ch\)/);

    assert.match(listPanel, /connectable: PublishingChannelKey\[\];/);
    assert.match(listPanel, /connect: \[network: PublishingChannelKey\]/);
    assert.match(listPanel, /emit\('connect', network\)/);

    assert.match(publishing, /<PublishingHeader[\s\S]*?@connect="connect"/);
    assert.match(publishing, /<PostListPanel[\s\S]*?:connectable="listConnectable"[\s\S]*?@connect="connect"/);

    assert.match(composer, /connectionTarget\(props\.network, props\.channels, connectTarget\)/);
    assert.match(composer, /driver: target\.driver/);
    assert.match(composer, /target\.deliveryTarget/);
});
