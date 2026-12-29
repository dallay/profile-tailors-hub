import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { parse } from '@vue/compiler-sfc';

const read = (path) => readFileSync(new URL(path, import.meta.url), 'utf8');
const posts = read('../../resources/js/components/newsletters/NewsletterPosts.vue');
const subscribers = read('../../resources/js/components/newsletters/NewsletterSubscribers.vue');
const workspace = read('../../resources/js/components/newsletters/workspace.ts');
const source = posts + subscribers;

function buttonContaining(needle) {
    return [...source.matchAll(/<Button\b[\s\S]*?<\/Button\s*>/g)]
        .map(([button]) => button)
        .find((button) => button.includes(needle));
}

test('newsletter page hides owner-only actions from members', () => {
    assert.deepEqual(parse(posts).errors, []);
    assert.deepEqual(parse(subscribers).errors, []);

    const review = buttonContaining('review(editing)');
    assert.ok(review, 'expected a review and send button');
    assert.match(review, /v-if="isOwner/);

    // The send control itself lives on the review page, inside the owner-only part.
    const reviewPage = read('../../resources/js/pages/NewsletterCampaignReview.vue');
    assert.deepEqual(parse(reviewPage).errors, []);
    const ownerPart = reviewPage.match(/<CardContent v-if="isOwner"[\s\S]*?<\/CardContent>/);
    assert.ok(ownerPart, 'expected an owner-only send section');
    assert.match(ownerPart[0], /@click="send"/);
    assert.equal(reviewPage.match(/@click="send"/g).length, 1, 'no send control outside it');

    const unsubscribe = buttonContaining('unsubscribe(subscriber.id)');
    assert.ok(unsubscribe, 'expected a record unsubscribe button');
    assert.match(unsubscribe, /v-if="isOwner/);
});

test('newsletter page reads the owner role from the active workspace', () => {
    assert.match(workspace, /const isOwner = computed\(\(\) => props\.activeWorkspace\.role === 'owner'\);/);
    assert.match(workspace, /activeWorkspace: \{ id: string; name: string; role: string \};/);
});

test('newsletter page keeps the subscriber list owner-only', () => {
    const list = [...source.matchAll(/<section\b[\s\S]*?<\/section>/g)]
        .map(([section]) => section)
        .find((section) => section.includes('subscriber.email'));
    assert.ok(list, 'expected the subscriber list');

    // The guard has to sit on the section itself: a descendant button can carry the same
    // condition and would keep this test green after the section loses its guard.
    const listOpening = list.match(/<section\b[^>]*>/);
    assert.ok(listOpening, 'expected the subscriber list to open with a section tag');
    assert.match(listOpening[0], /v-if="isOwner\s*&&\s*subscribers"/);

    const pagination = [...source.matchAll(/<nav\b[\s\S]*?<\/nav>/g)]
        .map(([nav]) => nav)
        .find((nav) => nav.includes('subscribers.previous_page_url'));
    assert.ok(pagination, 'expected the subscriber pagination');

    const paginationOpening = pagination.match(/<nav\b[^>]*>/);
    assert.ok(paginationOpening, 'expected the pagination to open with a nav tag');
    assert.match(paginationOpening[0], /v-if="isOwner\s*&&\s*subscribers/);
});

test('newsletter page hides CSV subscriber import controls from non-owners', () => {
    const csvImport = read('../../resources/js/components/newsletters/NewsletterSubscriberImport.vue');
    assert.deepEqual(parse(csvImport).errors, []);
    assert.match(subscribers, /<NewsletterSubscriberImport\s+v-if="isOwner"\s*\/>/);
    for (const controlId of [
        'csv-import-file',
        'csv-import-email-column',
        'csv-import-status-column',
        'csv-import-consent-source',
        'csv-import-confirmed',
    ]) {
        assert.match(csvImport, new RegExp(`id="${controlId}"`), `expected input id ${controlId}`);
        assert.match(csvImport, new RegExp(`for="${controlId}"`), `expected label for ${controlId}`);
    }
});
