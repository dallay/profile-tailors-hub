import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const { setupSteps, percentOf, deliveryRecords } = await import('../../resources/js/lib/newsletter-overview.ts');
const navigation = await import('../../resources/js/lib/application-navigation.ts');

const page = readFileSync(new URL('../../resources/js/pages/Newsletters.vue', import.meta.url), 'utf8');

const byName = (left, right) => left.localeCompare(right);
const fresh = { description: '', senderDomainStatus: null, templates: 0, subscribers: 0, deliveries: 0 };

test('every newsletter navigation item opens a screen of its own tab', () => {
    const screens = page.match(/const screens: Record<NewsletterTab, Component> = \{([\s\S]*?)\};/);
    assert.ok(screens, 'expected the tab to screen map');
    const mapped = [...screens[1].matchAll(/^\s+([a-z]+): Newsletter[A-Za-z]+,$/gm)].map(([, tab]) => tab);

    const tabs = navigation
        .contextNavigation('newsletters', 42, 17)
        .flatMap((group) => group.items)
        .map(({ id }) => id);

    assert.deepEqual(mapped.toSorted(byName), tabs.toSorted(byName));
    for (const tab of tabs) {
        assert.equal(navigation.newsletterTabFromUrl(`/w/42/newsletters?tab=${tab}`), tab);
    }
});

test('a newsletters URL without a known tab opens the overview', () => {
    assert.equal(navigation.newsletterTabFromUrl('/w/42/newsletters'), 'overview');
    assert.equal(navigation.newsletterTabFromUrl('/w/42/newsletters?tab=nope'), 'overview');
    assert.equal(navigation.newsletterTabFromUrl('/w/42/newsletters?tab=campaigns'), 'issues');
});

test('a fresh publication has every setup step left, each pointing to the screen that completes it', () => {
    assert.deepEqual(
        setupSteps(fresh).map(({ id, done, tab }) => [id, done, tab]),
        [
            ['identity', false, 'appearance'],
            ['sender', false, 'sending'],
            ['template', false, 'templates'],
            ['subscribers', false, 'subscribers'],
            ['first-issue', false, 'issues'],
        ],
    );
});

test('setup steps are done only when the proving record exists', () => {
    const steps = setupSteps({
        description: '  Weekly notes  ',
        senderDomainStatus: 'verified',
        templates: 1,
        subscribers: 3,
        deliveries: 2,
    });
    assert.ok(steps.every(({ done }) => done));

    assert.equal(setupSteps({ ...fresh, description: '   ' })[0].done, false);
    assert.equal(setupSteps({ ...fresh, senderDomainStatus: 'pending' })[1].done, false);
    assert.equal(setupSteps({ ...fresh, senderDomainStatus: 'failed' })[1].done, false);
});

test('percentages need a denominator', () => {
    assert.equal(percentOf(0, 0), null);
    assert.equal(percentOf(3, 0), null);
    assert.equal(percentOf(1, -2), null);
    assert.equal(percentOf(Number.NaN, 4), null);
    assert.equal(percentOf(0, 4), 0);
    assert.equal(percentOf(1, 3), 33);
    assert.equal(percentOf(2, 3), 67);
    assert.equal(percentOf(5, 5), 100);
});

test('delivery records count every delivery state once', () => {
    assert.equal(deliveryRecords({ sent: 4, pending: 3, uncertain: 2, failed: 1, suppressed: 5 }), 15);
    assert.equal(deliveryRecords({ sent: 0, pending: 0, uncertain: 0, failed: 0, suppressed: 0 }), 0);
});
