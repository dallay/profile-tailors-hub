import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { parse } from '@vue/compiler-sfc';

const { errorPageActions, formatRequestError, mapRequestError } =
    await import('../../resources/js/lib/request-errors.ts');

function requestError(status, message = 'raw', body) {
    const err = new Error(message);
    err.status = status;
    err.body = body;
    return err;
}

function readVue(relativePath) {
    const source = readFileSync(new URL(relativePath, import.meta.url), 'utf8');
    const { descriptor, errors } = parse(source);
    assert.deepEqual(errors, [], `${relativePath} should parse cleanly`);
    return { source, descriptor };
}

test('mapRequestError maps every handled HTTP status and network error to distinct bilingual copy', () => {
    const statuses = [403, 404, 409, 422, 429, 500, 503];
    const englishMessages = new Set();
    const spanishMessages = new Set();

    for (const status of statuses) {
        const mapped = mapRequestError(requestError(status, 'raw'));
        const [en, es] = mapped.message;
        assert.ok(en.length > 0 && es.length > 0, `status ${status} has both languages`);
        assert.notEqual(en, es, `status ${status} translates to Spanish`);
        englishMessages.add(en);
        spanishMessages.add(es);
    }

    assert.equal(englishMessages.size, statuses.length, 'each status has distinct English copy');
    assert.equal(spanishMessages.size, statuses.length, 'each status has distinct Spanish copy');

    const network = mapRequestError(new TypeError('Failed to fetch'));
    assert.notEqual(network.message[0], network.message[1]);
    assert.equal(network.recovery, 'retry');
    assert.ok(!englishMessages.has(network.message[0]), 'network error has distinct English copy');
});

test('mapRequestError selects safe recovery modes and switches 5xx/network to refresh when delivery is uncertain', () => {
    assert.equal(mapRequestError(requestError(403, '')).recovery, 'none');
    assert.equal(mapRequestError(requestError(404, '')).recovery, 'refresh');
    assert.equal(mapRequestError(requestError(409, '')).recovery, 'refresh');
    assert.equal(mapRequestError(requestError(422, '')).recovery, 'none');
    assert.equal(mapRequestError(requestError(429, '')).recovery, 'retry');
    assert.equal(mapRequestError(requestError(500, '')).recovery, 'retry');
    assert.equal(mapRequestError(requestError(503, '')).recovery, 'retry');
    assert.equal(mapRequestError(new TypeError('offline')).recovery, 'retry');

    assert.equal(mapRequestError(requestError(500, ''), { uncertainDelivery: true }).recovery, 'refresh');
    assert.equal(mapRequestError(requestError(502, ''), { uncertainDelivery: true }).recovery, 'refresh');
    assert.equal(mapRequestError(requestError(503, ''), { uncertainDelivery: true }).recovery, 'refresh');
    assert.equal(mapRequestError(new TypeError('offline'), { uncertainDelivery: true }).recovery, 'refresh');
    assert.equal(mapRequestError(requestError(429, ''), { uncertainDelivery: true }).recovery, 'retry');
});

test('formatRequestError applies translator and status overrides', () => {
    const en = (english) => english;
    const es = (_english, spanish) => spanish;
    const override = {
        403: {
            message: ['Only its author can send this post.', 'Solo su autor puede enviar esta publicación.'],
            recovery: 'none',
        },
    };

    const english = formatRequestError(requestError(403, ''), en, { overrides: override });
    const spanish = formatRequestError(requestError(403, ''), es, { overrides: override });
    assert.deepEqual(english, { message: 'Only its author can send this post.', recovery: 'none' });
    assert.deepEqual(spanish, { message: 'Solo su autor puede enviar esta publicación.', recovery: 'none' });
});

test('errorPageActions returns status-aware recovery actions for 401, 403, 404, 419, 500, and 503', () => {
    for (const status of [401, 419]) {
        for (const signedIn of [true, false]) {
            const actions = errorPageActions(status, signedIn, true);
            assert.equal(actions.length, 1);
            assert.equal(actions[0].kind, 'link');
            assert.equal(actions[0].href, '/login');
            assert.equal(actions[0].primary, true);
            assert.notEqual(actions[0].label[0], actions[0].label[1]);
        }
    }

    for (const status of [403, 404]) {
        const signedInWithHistory = errorPageActions(status, true, true);
        assert.equal(signedInWithHistory.length, 2);
        assert.equal(signedInWithHistory[0].href, '/');
        assert.equal(signedInWithHistory[0].primary, true);
        assert.equal(signedInWithHistory[1].kind, 'back');
        assert.equal(signedInWithHistory[1].primary, false);

        const signedOutNoHistory = errorPageActions(status, false, false);
        assert.equal(signedOutNoHistory.length, 1);
        assert.equal(signedOutNoHistory[0].href, '/login');
        assert.equal(signedOutNoHistory[0].primary, true);
    }

    for (const status of [500, 503]) {
        const signedIn = errorPageActions(status, true, true);
        assert.equal(signedIn.length, 2);
        assert.equal(signedIn[0].kind, 'reload');
        assert.equal(signedIn[0].primary, true);
        assert.equal(signedIn[1].kind, 'link');
        assert.equal(signedIn[1].href, '/');
        assert.equal(signedIn[1].primary, false);

        const signedOut = errorPageActions(status, false, false);
        assert.equal(signedOut.length, 2);
        assert.equal(signedOut[0].kind, 'reload');
        assert.equal(signedOut[1].href, '/login');
    }
});

test('ActionAlert and ActionEmptyState build on shared UI primitives with accessible controls', () => {
    const alert = readVue('../../resources/js/components/ActionAlert.vue');
    assert.match(alert.source, /from '@\/components\/ui\/alert'/);
    assert.match(alert.source, /<Alert\b/);
    assert.match(alert.source, /<AlertDescription>/);
    assert.match(alert.source, /<AlertAction\b/);
    assert.match(alert.source, /type="button"/);

    const emptyState = readVue('../../resources/js/components/ActionEmptyState.vue');
    assert.match(emptyState.source, /from '@\/components\/ui\/empty'/);
    assert.match(emptyState.source, /<Empty\b/);
    assert.match(emptyState.source, /<EmptyHeader>/);
    assert.match(emptyState.source, /<EmptyTitle\b/);
    assert.match(emptyState.source, /<EmptyDescription>/);
    assert.match(emptyState.source, /<EmptyContent\b/);
    assert.match(emptyState.source, /<Link :href="action\.href">/);
    assert.match(emptyState.source, /type="button"/);
});

test('Error.vue reads shared accountName and wires recovery actions', () => {
    const errorPage = readVue('../../resources/js/pages/Error.vue');
    assert.match(errorPage.source, /accountName\?: string/);
    assert.match(errorPage.source, /usePage<\{ accountName\?: string \}>\(\)/);
    assert.match(errorPage.source, /errorPageActions\(props\.error\.status, signedIn\.value, canGoBack\.value\)/);
    assert.match(errorPage.source, /window\.location\.reload\(\)/);
    assert.match(errorPage.source, /window\.history\.back\(\)/);
});

test('Publishing.vue uses formatRequestError, ActionAlert, and ActionEmptyState with calm attention zero-state', () => {
    const publishing = readVue('../../resources/js/features/social/pages/Publishing.vue');
    const composer = readFileSync(
        new URL('../../resources/js/features/social/composables/usePostComposer.ts', import.meta.url),
        'utf8',
    );
    const composerFooter = readVue('../../resources/js/features/social/components/ComposerFooter.vue');
    const listPanel = readVue('../../resources/js/features/social/components/PostListPanel.vue');
    assert.match(composer, /formatRequestError\(reason, legacyT,/);
    assert.match(composer, /uncertainDelivery: \['publish', 'queue', 'schedule'\]\.includes\(action\)/);
    assert.match(composer, /Only its author can send this post/);
    assert.match(publishing.source, /<ActionAlert[\s\S]*v-if="error && !open"/);
    assert.match(composerFooter.source, /<ActionAlert[\s\S]*v-if="error"/);
    assert.doesNotMatch(publishing.source, /<p v-if="error && !open" role="alert">/);
    assert.match(listPanel.source, /if \(props\.view === 'attention'\) return \[\];/);
    assert.match(listPanel.source, /<ActionEmptyState[\s\S]*:actions="emptyListActions"/);
});

test('PublishingQueue, Dashboard, and Links adopt ActionEmptyState and respect permissions and calm states', () => {
    const queue = readVue('../../resources/js/features/social/components/PublishingQueue.vue');
    assert.match(queue.source, /<ActionEmptyState/);
    assert.match(queue.source, /props\.scheduleEnabled/);
    assert.match(queue.source, /props\.preferencesHref/);

    const dashboard = readVue('../../resources/js/pages/Dashboard.vue');
    const dashboardEmptyStates = [...dashboard.source.matchAll(/<ActionEmptyState[\s\S]*?\/>/g)].map(([m]) => m);
    assert.equal(dashboardEmptyStates.length, 4);
    assert.doesNotMatch(dashboardEmptyStates[0], /:actions=/, 'Needs attention empty state stays calm without CTAs');
    assert.match(dashboardEmptyStates[1], /:actions="upcomingEmptyActions"/);
    assert.match(dashboardEmptyStates[2], /:actions="draftsEmptyActions"/);
    assert.match(dashboardEmptyStates[3], /:actions="performanceEmptyActions"/);

    const links = readVue('../../resources/js/pages/Links.vue');
    const linksEmptyStates = [...links.source.matchAll(/<ActionEmptyState[\s\S]*?\/>/g)].map(([m]) => m);
    assert.equal(linksEmptyStates.length, 4);
    assert.match(links.source, /domainEmptyActions = computed[\s\S]*isOwner\.value\s*\?/);
    assert.match(links.source, /collectionEmptyActions = computed[\s\S]*isOwner\.value\s*\?/);
    assert.match(links.source, /analyticsEmptyActions = computed[\s\S]*\?view=short-links/);
    assert.match(links.source, /shortLinksEmptyActions = computed[\s\S]*edit\(\)/);
});
