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

const memory = await import('../../resources/js/lib/newsletter-draft-memory.ts');
const saved = { id: 'draft-1', state: 'draft', subject: 'Saved subject', body: 'Saved body', revision: 3 };

test('a remembered draft edit keeps the campaign it edits, and only within its publication', () => {
    const drafts = memory.createDraftMemory();
    const main = memory.draftKey('ws', 'main');
    const second = memory.draftKey('ws', 'second');
    drafts.remember(main, {
        ...memory.emptyDraft(),
        editing: saved,
        subject: 'Edited subject',
        body: 'Saved body',
        revision: 3,
    });

    assert.deepEqual(drafts.recall(main), {
        editing: saved,
        subject: 'Edited subject',
        body: 'Saved body',
        format: 'text',
        document: undefined,
        revision: 3,
    });
    assert.deepEqual(drafts.recall(second), memory.emptyDraft());
    assert.deepEqual(drafts.recall(memory.draftKey('other-ws', 'main')), memory.emptyDraft());
});

test('an empty composer forgets its publication draft', () => {
    const drafts = memory.createDraftMemory();
    const key = memory.draftKey('ws', 'main');
    drafts.remember(key, { ...memory.emptyDraft(), subject: 'New idea' });
    drafts.remember(key, memory.emptyDraft());
    assert.deepEqual(drafts.recall(key), memory.emptyDraft());
});

test('recalled drafts are copies, so typing does not rewrite the memory', () => {
    const drafts = memory.createDraftMemory();
    const key = memory.draftKey('ws', 'main');
    drafts.remember(key, { ...memory.emptyDraft(), subject: 'Kept' });
    drafts.recall(key).subject = 'Changed elsewhere';
    assert.equal(drafts.recall(key).subject, 'Kept');
});

test('unsaved changes compare an edit with its campaign and a new draft with nothing', () => {
    assert.equal(memory.hasUnsavedChanges(memory.emptyDraft()), false);
    assert.equal(memory.hasUnsavedChanges({ ...memory.emptyDraft(), subject: '  ' }), false);
    assert.equal(memory.hasUnsavedChanges({ ...memory.emptyDraft(), body: 'text' }), true);
    assert.equal(
        memory.hasUnsavedChanges({
            ...memory.emptyDraft(),
            editing: saved,
            subject: saved.subject,
            body: saved.body,
            revision: 3,
        }),
        false,
    );
    assert.equal(
        memory.hasUnsavedChanges({
            ...memory.emptyDraft(),
            editing: saved,
            subject: 'Other',
            body: saved.body,
            revision: 3,
        }),
        true,
    );
});

test('editing a campaign and using a template fetch full bodies on demand with busy and confirm guards', () => {
    const workspaceSrc = readFileSync(
        new URL('../../resources/js/components/newsletters/workspace.ts', import.meta.url),
        'utf8',
    );
    const postsSrc = readFileSync(
        new URL('../../resources/js/components/newsletters/NewsletterPosts.vue', import.meta.url),
        'utf8',
    );
    const templatesSrc = readFileSync(
        new URL('../../resources/js/components/newsletters/NewsletterTemplates.vue', import.meta.url),
        'utf8',
    );
    const overviewSrc = readFileSync(
        new URL('../../resources/js/components/newsletters/NewsletterOverview.vue', import.meta.url),
        'utf8',
    );

    // Workspace exposes on-demand fetchers, folds loadingItem into busy, and cancels stale requests.
    assert.match(workspaceSrc, /loadingItem\.value \|\|/);
    assert.match(workspaceSrc, /\/campaigns\/\$\{campaignId\}\/content\?/);
    assert.match(workspaceSrc, /\/templates\/\$\{templateId\}\?/);
    assert.match(workspaceSrc, /new AbortController\(\)/);
    assert.match(workspaceSrc, /signal: controller\.signal/);
    assert.match(workspaceSrc, /router\.on\('start', cancelPendingItemFetch\)/);
    assert.match(workspaceSrc, /window\.addEventListener\('popstate', cancelPendingItemFetch\)/);
    assert.match(workspaceSrc, /onScopeDispose\(/);
    assert.match(workspaceSrc, /if \(!isCurrent\(\)\) return null;/);
    assert.match(workspaceSrc, /if \(token === itemRequestToken\)/);

    // NewsletterPosts.vue loads campaign content on demand while guarding busy and unsaved edits.
    assert.match(postsSrc, /async function edit\(/);
    assert.match(postsSrc, /if \(busy\.value\) return;/);
    assert.match(postsSrc, /<ConfirmActionDialog/);
    assert.match(postsSrc, /const loaded = await fetchCampaignContent\(campaign\.id\);/);
    assert.match(postsSrc, /editCampaign\(loaded\);/);

    // NewsletterTemplates.vue loads full template body on demand while guarding busy and unsaved edits.
    assert.match(templatesSrc, /async function applyTemplate\(/);
    assert.match(templatesSrc, /function useTemplate\(/);
    assert.match(templatesSrc, /if \(busy\.value\) return;/);
    assert.match(templatesSrc, /<ConfirmActionDialog/);
    assert.match(templatesSrc, /const loaded = await fetchTemplate\(template\.id\);/);
    assert.match(templatesSrc, /campaignForm\.body = loaded\.body;/);
    assert.match(templatesSrc, /:disabled="busy"[^>]*@click="useTemplate\(template\)"/);

    // NewsletterOverview.vue still detects saved templates for setupSteps via templates.value.length.
    assert.match(overviewSrc, /templates: templates\.value\.length/);
});
