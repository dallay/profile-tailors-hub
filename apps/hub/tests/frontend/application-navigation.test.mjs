import assert from 'node:assert/strict';
import { test } from 'node:test';

const navigation = await import('../../resources/js/lib/application-navigation.ts').catch(() => ({}));

function itemFor(product, id, publicationId) {
    return navigation
        .contextNavigation(product, 42, publicationId)
        .flatMap((group) => group.items)
        .find((item) => item.id === id);
}

test('global product rail points to the existing workspace routes', () => {
    assert.equal(typeof navigation.productRailItems, 'function');
    if (typeof navigation.productRailItems !== 'function') return;

    const items = navigation.productRailItems(42);
    assert.deepEqual(
        items.map(({ id }) => id),
        ['overview', 'ideas', 'social', 'newsletters', 'feedback', 'links', 'settings', 'workspaces'],
    );
    assert.deepEqual(
        items.map(({ href }) => href),
        [
            '/',
            '/w/42/ideas',
            '/w/42/publishing',
            '/w/42/newsletters',
            '/w/42/feedback',
            '/w/42/links',
            '/workspaces/42',
            '/workspaces',
        ],
    );
    assert.deepEqual(
        navigation.productRailItems().map(({ id }) => id),
        ['overview', 'workspaces'],
    );
});

test('the product rail leaves out products that are off and keeps the rest', () => {
    const ids = (features) => navigation.productRailItems(42, features).map(({ id }) => id);
    const all = ['overview', 'ideas', 'social', 'newsletters', 'feedback', 'links', 'settings', 'workspaces'];

    for (const product of ['ideas', 'social', 'newsletters', 'feedback', 'links']) {
        assert.deepEqual(
            ids({ [product]: false }),
            all.filter((id) => id !== product),
        );
    }
    // Error pages may carry no features; the server still decides what answers.
    assert.deepEqual(ids(null), all);
    assert.deepEqual(ids({ social: true }), all);
});

test('context navigation contains only supported product views', () => {
    assert.equal(typeof navigation.contextNavigation, 'function');
    if (typeof navigation.contextNavigation !== 'function') return;

    const groups = navigation.contextNavigation('social', 42);
    assert.deepEqual(
        groups.map(({ id }) => id),
        ['create', 'publish', 'analyze', 'channels', 'settings'],
    );
    const social = groups.flatMap((group) => group.items);
    assert.deepEqual(
        social.map(({ id, href }) => [id, href]),
        [
            ['drafts', '/w/42/publishing?view=drafts'],
            ['media', '/w/42/publishing?view=media'],
            ['calendar', '/w/42/publishing?view=week'],
            ['queue', '/w/42/publishing?view=queue'],
            ['published', '/w/42/publishing?view=published'],
            ['posts', '/w/42/publishing?view=list'],
            ['insights', '/w/42/publishing?view=insights'],
            ['reports', '/w/42/publishing?view=reports'],
            ['linkedin', '/w/42/publishing?network=linkedin'],
            ['threads', '/w/42/publishing?network=threads'],
            ['channel-settings', '/w/42/publishing?view=channels'],
            ['preferences', '/w/42/publishing?view=preferences'],
        ],
    );

    const newsletterGroups = navigation.contextNavigation('newsletters', 42, 17);
    assert.deepEqual(
        newsletterGroups.map(({ id }) => id),
        ['home', 'publish', 'audience', 'automation', 'website', 'grow', 'analyze', 'settings'],
    );
    const newsletters = newsletterGroups.flatMap((group) => group.items);
    assert.deepEqual(
        newsletters.map(({ id, href }) => [id, href]),
        [
            ['overview', '/w/42/newsletters?publicationId=17&tab=overview'],
            ['issues', '/w/42/newsletters?publicationId=17&tab=issues'],
            ['drafts', '/w/42/newsletters?publicationId=17&tab=drafts'],
            ['templates', '/w/42/newsletters?publicationId=17&tab=templates'],
            ['subscribers', '/w/42/newsletters?publicationId=17&tab=subscribers'],
            ['segments', '/w/42/newsletters?publicationId=17&tab=segments'],
            ['forms', '/w/42/newsletters?publicationId=17&tab=forms'],
            ['workflows', '/w/42/newsletters?publicationId=17&tab=workflows'],
            ['sequences', '/w/42/newsletters?publicationId=17&tab=sequences'],
            ['pages', '/w/42/newsletters?publicationId=17&tab=pages'],
            ['appearance', '/w/42/newsletters?publicationId=17&tab=appearance'],
            ['recommendations', '/w/42/newsletters?publicationId=17&tab=recommendations'],
            ['referrals', '/w/42/newsletters?publicationId=17&tab=referrals'],
            ['analytics', '/w/42/newsletters?publicationId=17&tab=analytics'],
            ['deliverability', '/w/42/newsletters?publicationId=17&tab=deliverability'],
            ['sending', '/w/42/newsletters?publicationId=17&tab=sending'],
            ['domains', '/w/42/newsletters?publicationId=17&tab=domains'],
        ],
    );
    assert.deepEqual(
        navigation.contextNavigation('feedback', 42).flatMap((group) => group.items.map(({ href }) => href)),
        ['/w/42/feedback'],
    );
    assert.deepEqual(
        navigation.contextNavigation('links', 42).flatMap((group) => group.items.map(({ href }) => href)),
        [
            '/w/42/links?view=short-links',
            '/w/42/links?view=collections',
            '/w/42/links?view=domains',
            '/w/42/links?view=analytics',
            '/w/42/links?view=preferences',
        ],
    );
});

test('active product and contextual item follow route and supported query state', () => {
    assert.equal(typeof navigation.productForUrl, 'function');
    assert.equal(typeof navigation.isContextItemActive, 'function');
    if (typeof navigation.productForUrl !== 'function' || typeof navigation.isContextItemActive !== 'function') return;

    assert.equal(navigation.productForUrl('/'), 'overview');
    assert.equal(navigation.productForUrl('/w/42/publishing?view=week'), 'social');
    assert.equal(navigation.productForUrl('/w/42/newsletters?tab=subscribers'), 'newsletters');
    assert.equal(navigation.productForUrl('/w/42/feedback'), 'feedback');
    assert.equal(navigation.productForUrl('/w/42/links'), 'links');

    assert.equal(navigation.isContextItemActive('/w/42/publishing', itemFor('social', 'posts')), true);
    assert.equal(navigation.isContextItemActive('/w/42/publishing?view=week', itemFor('social', 'calendar')), true);
    assert.equal(navigation.isContextItemActive('/w/42/publishing?view=month', itemFor('social', 'calendar')), true);
    assert.equal(navigation.productForUrl('/w/42/ideas'), 'ideas');
    assert.equal(navigation.isContextItemActive('/w/42/ideas', itemFor('ideas', 'ideas')), true);
    assert.equal(navigation.productForUrl('/w/42/ideas/templates'), 'ideas');
    assert.equal(navigation.isContextItemActive('/w/42/ideas/templates', itemFor('ideas', 'templates')), true);
    assert.equal(navigation.isContextItemActive('/w/42/ideas/templates', itemFor('ideas', 'ideas')), false);
    assert.equal(navigation.productForUrl('/w/42/ideas/feeds'), 'ideas');
    assert.equal(navigation.isContextItemActive('/w/42/ideas/feeds?feed=1', itemFor('ideas', 'feeds')), true);
    assert.equal(navigation.isContextItemActive('/w/42/ideas/feeds', itemFor('ideas', 'ideas')), false);
    assert.equal(navigation.isContextItemActive('/w/42/publishing?view=queue', itemFor('social', 'queue')), true);
    assert.equal(
        navigation.isContextItemActive('/w/42/publishing?view=preferences', itemFor('social', 'preferences')),
        true,
    );
    assert.equal(
        navigation.isContextItemActive('/w/42/publishing?view=published', itemFor('social', 'published')),
        true,
    );
    assert.equal(navigation.isContextItemActive('/w/42/publishing?view=insights', itemFor('social', 'insights')), true);
    assert.equal(navigation.isContextItemActive('/w/42/publishing?view=reports', itemFor('social', 'reports')), true);
    assert.equal(navigation.isContextItemActive('/w/42/publishing', itemFor('social', 'linkedin')), true);
    assert.equal(
        navigation.isContextItemActive('/w/42/publishing?network=threads', itemFor('social', 'threads')),
        true,
    );
    assert.equal(navigation.isContextItemActive('/w/42/newsletters', itemFor('newsletters', 'overview')), true);
    assert.equal(navigation.isContextItemActive('/w/42/newsletters', itemFor('newsletters', 'issues')), false);
    assert.equal(
        navigation.isContextItemActive('/w/42/newsletters?tab=campaigns', itemFor('newsletters', 'issues')),
        true,
    );
    assert.equal(
        navigation.isContextItemActive(
            '/w/42/newsletters?publicationId=17&tab=drafts',
            itemFor('newsletters', 'drafts', 17),
        ),
        true,
    );
    assert.equal(
        navigation.isContextItemActive('/w/42/newsletters?tab=subscribers', itemFor('newsletters', 'subscribers')),
        true,
    );
    assert.equal(
        navigation.isContextItemActive(
            '/w/42/newsletters?subscribers_page=2&campaigns_page=1&tab=subscribers',
            itemFor('newsletters', 'subscribers', 17),
        ),
        true,
    );
});

test('workspace settings stay scoped and platform administration is limited to platform admins', () => {
    const memberItems = navigation.productRailItems(42);

    assert.equal(memberItems.find(({ id }) => id === 'settings')?.href, '/workspaces/42');
    assert.equal(navigation.platformAdminNavigationItem(false), undefined);
    assert.equal(navigation.platformAdminNavigationItem(true)?.href, '/platform');
    assert.equal(navigation.productForUrl('/workspaces/42'), 'settings');
    assert.equal(navigation.productForUrl('/platform'), 'platform');
    assert.equal(
        navigation.isContextItemActive('/workspaces/42', navigation.contextNavigation('settings', 42)[0].items[0]),
        true,
    );
    assert.equal(
        navigation.isContextItemActive('/platform', navigation.contextNavigation('platform')[0].items[0]),
        true,
    );
});

test('links sections preserve the workspace and active view', () => {
    assert.deepEqual(
        navigation.contextNavigation('links', 42).map(({ id }) => id),
        ['manage', 'branding', 'analyze', 'settings'],
    );
    assert.deepEqual(
        navigation.contextNavigation('links', 42).flatMap(({ items }) => items.map(({ id, href }) => [id, href])),
        [
            ['short-links', '/w/42/links?view=short-links'],
            ['collections', '/w/42/links?view=collections'],
            ['domains', '/w/42/links?view=domains'],
            ['analytics', '/w/42/links?view=analytics'],
            ['preferences', '/w/42/links?view=preferences'],
        ],
    );
    assert.equal(navigation.isContextItemActive('/w/42/links?view=domains', itemFor('links', 'domains')), true);
});

test('product view state is parsed safely from the current URL', () => {
    assert.equal(typeof navigation.publishingViewFromUrl, 'function');
    assert.equal(typeof navigation.newsletterTabFromUrl, 'function');
    if (typeof navigation.publishingViewFromUrl !== 'function' || typeof navigation.newsletterTabFromUrl !== 'function')
        return;

    assert.equal(navigation.publishingViewFromUrl('/w/42/publishing?view=week'), 'week');
    assert.equal(navigation.publishingViewFromUrl('/w/42/publishing?view=month'), 'month');
    // Ideas left Social for their own product; an old link shows the post list.
    assert.equal(navigation.publishingViewFromUrl('/w/42/publishing?view=ideas'), 'list');
    assert.equal(navigation.publishingViewFromUrl('/w/42/publishing?view=drafts'), 'drafts');
    assert.equal(navigation.publishingViewFromUrl('/w/42/publishing?view=media'), 'media');
    assert.equal(navigation.publishingViewFromUrl('/w/42/publishing?view=queue'), 'queue');
    assert.equal(navigation.publishingViewFromUrl('/w/42/publishing?view=published'), 'published');
    assert.equal(navigation.publishingViewFromUrl('/w/42/publishing?view=preferences'), 'preferences');
    assert.equal(navigation.publishingViewFromUrl('/w/42/publishing?view=community'), 'list');
    assert.equal(navigation.publishingViewFromUrl('/w/42/publishing?view=inbox'), 'list');
    assert.equal(navigation.publishingViewFromUrl('/w/42/publishing?view=insights'), 'insights');
    assert.equal(navigation.publishingViewFromUrl('/w/42/publishing?view=reports'), 'reports');
    assert.equal(navigation.publishingViewFromUrl('/w/42/publishing?view=unknown'), 'list');
    assert.equal(navigation.newsletterTabFromUrl('/w/42/newsletters?tab=subscribers'), 'subscribers');
    assert.equal(navigation.newsletterTabFromUrl('/w/42/newsletters?tab=drafts'), 'drafts');
    assert.equal(navigation.newsletterTabFromUrl('/w/42/newsletters?tab=campaigns'), 'issues');
    assert.equal(navigation.newsletterTabFromUrl('/w/42/newsletters?tab=workflows'), 'workflows');
    assert.equal(navigation.newsletterTabFromUrl('/w/42/newsletters?tab=sequences'), 'sequences');
    assert.equal(navigation.newsletterTabFromUrl('/w/42/newsletters?tab=pages'), 'pages');
    assert.equal(navigation.newsletterTabFromUrl('/w/42/newsletters?tab=appearance'), 'appearance');
    assert.equal(navigation.newsletterTabFromUrl('/w/42/newsletters?tab=recommendations'), 'recommendations');
    assert.equal(navigation.newsletterTabFromUrl('/w/42/newsletters?tab=referrals'), 'referrals');
    assert.equal(navigation.newsletterTabFromUrl('/w/42/newsletters?tab=sending'), 'sending');
    assert.equal(navigation.newsletterTabFromUrl('/w/42/newsletters?tab=domains'), 'domains');
    assert.equal(navigation.newsletterTabFromUrl('/w/42/newsletters?tab=analytics'), 'analytics');
    assert.equal(navigation.newsletterTabFromUrl('/w/42/newsletters?tab=deliverability'), 'deliverability');
    assert.equal(navigation.newsletterTabFromUrl('/w/42/newsletters?tab=unknown'), 'overview');
    assert.equal(navigation.newsletterTabFromUrl('/w/42/newsletters?tab=issues'), 'issues');
});

test('UUID workspace routes keep the active product', () => {
    assert.equal(navigation.productForUrl('/workspaces/archived'), 'overview');
    const id = '01944387-9325-7f07-bbc5-9d8bd4b94962';
    for (const product of ['ideas', 'social', 'newsletters', 'links', 'settings']) {
        const { href } = navigation.productRailItems(id).find((item) => item.id === product);
        assert.equal(navigation.productForUrl(href), product);
    }
});

test('social sections show every channel; only preferences keep the one being looked at', () => {
    assert.equal(typeof navigation.publishingNetworkFromUrl, 'function');
    if (typeof navigation.publishingNetworkFromUrl !== 'function') return;

    assert.equal(navigation.publishingNetworkFromUrl('/w/42/publishing?view=queue&network=threads'), 'threads');
    assert.equal(navigation.publishingNetworkFromUrl('/w/42/publishing?network=linkedin'), 'linkedin');
    assert.equal(navigation.publishingNetworkFromUrl('/w/42/publishing?view=queue'), undefined);
    assert.equal(navigation.publishingNetworkFromUrl('/w/42/publishing?network=x'), undefined);

    const items = navigation.contextNavigation('social', 42, undefined, 'threads').flatMap((group) => group.items);
    const hrefs = Object.fromEntries(items.map(({ id, href }) => [id, href]));
    assert.equal(hrefs.ideas, undefined);
    assert.equal(hrefs.calendar, '/w/42/publishing?view=week');
    assert.equal(hrefs.queue, '/w/42/publishing?view=queue');
    assert.equal(hrefs.preferences, '/w/42/publishing?view=preferences&network=threads');
    assert.equal(hrefs.linkedin, '/w/42/publishing?network=linkedin');
    assert.equal(hrefs.threads, '/w/42/publishing?network=threads');

    const queue = items.find((item) => item.id === 'queue');
    const threads = items.find((item) => item.id === 'threads');
    const url = '/w/42/publishing?view=queue&network=threads';
    assert.equal(navigation.isContextItemActive(url, queue), true);
    assert.equal(navigation.isContextItemActive(url, threads), true);
});
