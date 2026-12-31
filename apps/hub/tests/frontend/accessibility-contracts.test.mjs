import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { test } from 'node:test';
import { parse } from '@vue/compiler-sfc';

function source(path) {
    const file = readFileSync(new URL(path, import.meta.url), 'utf8');
    if (String(path).endsWith('.vue')) assert.deepEqual(parse(file).errors, []);
    return file;
}

/** The Newsletters page with its screens and shared state, read as one source. */
function newsletterSources() {
    const screens = new URL('../../resources/js/components/newsletters/', import.meta.url);
    const files = readdirSync(screens)
        .filter((name) => name.endsWith('.vue') || name.endsWith('.ts'))
        .sort()
        .map((name) => source(new URL(name, screens)));
    return [source('../../resources/js/pages/Newsletters.vue'), ...files].join('\n');
}

test('input group addon supports keyboard activation', () => {
    const addon = source('../../resources/js/components/ui/input-group/InputGroupAddon.vue');

    assert.match(addon, /:tabindex="props\.decorative \? undefined : 0"/);
    assert.match(addon, /:aria-hidden="props\.decorative \? true : undefined"/);
    assert.match(addon, /@keydown\.enter\.space=/);
});

test('form control primitives expose IDs for label association', () => {
    const paths = [
        '../../resources/js/components/ui/input-group/InputGroupInput.vue',
        '../../resources/js/components/ui/input-group/InputGroupTextarea.vue',
        '../../resources/js/components/ui/native-select/NativeSelect.vue',
        '../../resources/js/components/ui/textarea/Textarea.vue',
    ];

    for (const path of paths) {
        assert.match(source(path), /:id=/, `${path} should bind an ID to its form control`);
    }
});

test('calendar month and year selectors have localized accessible names', () => {
    const calendar = source('../../resources/js/components/ui/calendar/Calendar.vue');

    assert.match(calendar, /t\('common\.calendar\.month'\)/);
    assert.match(calendar, /t\('common\.calendar\.year'\)/);
});

test('hidden media upload input is associated with its visible label', () => {
    const mediaLibrary = source('../../resources/js/features/social/components/MediaLibrary.vue');

    assert.match(mediaLibrary, /:id="uploadInputId"/);
    assert.match(mediaLibrary, /:for="uploadInputId"/);
});

test('public newsletter pages define document titles and native status output', () => {
    const publicPage = source('../../resources/js/pages/NewsletterPublic.vue');
    const unsubscribePage = source('../../resources/js/pages/NewsletterUnsubscribe.vue');

    assert.match(publicPage, /<Head>\s*<title>[\s\S]*?<\/title>\s*<\/Head>/);
    assert.match(unsubscribePage, /<Head>\s*<title>[\s\S]*?<\/title>\s*<\/Head>/);
    assert.match(publicPage, /<output v-if="feedback"/);
    assert.match(unsubscribePage, /<output v-if="feedback"/);
    assert.doesNotMatch(publicPage, /role="status"/);
    assert.doesNotMatch(unsubscribePage, /role="status"/);
});

test('newsletter archive defines a document title element', () => {
    const archive = source('../../resources/js/pages/NewsletterArchive.vue');

    assert.match(archive, /<Head>\s*<title>\{\{ publication\.name \}\}<\/title>\s*<\/Head>/);
});

test('newsletter controls expose explicit accessible names', () => {
    const newsletters = newsletterSources();
    const controls = [
        'newsletter-publication',
        'publication-name',
        'template-name',
        'template-subject',
        'template-body',
        'segment-name',
        'segment-consent-source',
        'resend-api-key',
        'sender-name',
        'sender-email',
        'sender-domain',
        'newsletter-domain-name',
        'newsletter-domain-region',
        'appearance-name',
        'appearance-description',
        'appearance-accent-picker',
        'appearance-accent-color',
        'recommendation-name',
        'recommendation-url',
        'recommendation-description',
        'sequence-name',
    ];

    for (const id of controls) {
        const labelId = `${id}-label`;
        const control = new RegExp(
            `<(?:Input|Textarea|NativeSelect|select)\\b[^>]*\\bid="${id}"[^>]*\\baria-labelledby="${labelId}"`,
        );
        const label = newsletters.match(new RegExp(`<FieldLabel\\b[^>]*\\bfor="${id}"[^>]*/>`));

        assert.match(newsletters, control, `${id} should expose an explicit accessible name`);
        assert.ok(label?.[0].includes(`id="${labelId}"`), `${id} should reference its visible label`);
    }

    const preferences = source('../../resources/js/features/social/components/PublishingPreferences.vue');
    assert.match(preferences, /<FieldLabel\s+id="posting-time-zone-label"\s+for="posting-time-zone"/);
    assert.match(preferences, /id="posting-time-zone"[\s\S]*?aria-labelledby="posting-time-zone-label"/);
});

test('posting schedule add buttons use unique IDs and focus the visible button on errors', () => {
    const preferences = source('../../resources/js/features/social/components/PublishingPreferences.vue');
    const buttonIds = [...preferences.matchAll(/\bid="(add-posting-slot[^"]*)"/g)].map(([, id]) => id);

    assert.deepEqual(buttonIds, ['add-posting-slot-empty', 'add-posting-slot']);
    assert.match(preferences, /slots\.value\.length \? 'add-posting-slot' : 'add-posting-slot-empty'/);
});

test('newsletter and platform status messages use native output elements', () => {
    const newsletters = newsletterSources();
    const platformAdmin = source('../../resources/js/pages/PlatformAdmin.vue');

    assert.match(newsletters, /<output v-if="feedback"/);
    assert.match(platformAdmin, /<output v-else/);
    assert.doesNotMatch(newsletters, /role="status"/);
    assert.doesNotMatch(platformAdmin, /role="status"/);
});

test('newsletter pagination restores the active list tab from its URL', async () => {
    const newsletters = newsletterSources();
    const backend = readFileSync(new URL('../../src/newsletters/mod.rs', import.meta.url), 'utf8');
    const { newsletterTabFromUrl } = await import('../../resources/js/lib/application-navigation.ts');

    assert.match(newsletters, /newsletterTabFromUrl\(page\.url\)/);
    assert.equal(newsletterTabFromUrl('/w/42/newsletters?tab=subscribers'), 'subscribers');
    assert.equal(newsletterTabFromUrl('/w/42/newsletters'), 'overview');
    assert.equal(newsletterTabFromUrl('/w/42/newsletters?tab=campaigns'), 'issues');
    assert.match(backend, /&tab=\{tab\}/);
});

test('newsletter pagination preserves component state', () => {
    const newsletters = newsletterSources();
    const links = [...newsletters.matchAll(/<Link\b([^>]*)>/g)]
        .map(([, attributes]) => attributes)
        .filter((attributes) => /(?:previous|next)_page_url/.test(attributes));

    assert.equal(links.length, 6);
    assert.ok(links.every((attributes) => attributes.includes('preserve-state')));
});

test('newsletter draft editor uses UTF-8 bytes and shows a body-specific limit error', () => {
    const newsletters = newsletterSources();
    const validation = readFileSync(
        new URL('../../resources/js/lib/newsletter-validation.ts', import.meta.url),
        'utf8',
    );

    assert.match(validation, /new TextEncoder\(\)\.encode\(body\.trim\(\)\)\.byteLength/);
    assert.match(newsletters, /isCampaignBodyWithinByteLimit\(campaignForm\.body\)/);
    assert.match(newsletters, /campaignBodyError \|\| campaignForm\.errors\.body/);
    assert.doesNotMatch(newsletters, /maxlength="100000"/);
});

test('newsletter actions clear errors from every form after success', () => {
    const newsletters = newsletterSources();
    const clearErrors = newsletters.match(/function clearErrors\(\) \{([^}]*)\}/);

    assert.ok(clearErrors);
    for (const form of ['campaignForm', 'subscriberForm', 'sendForm', 'actionForm']) {
        assert.match(clearErrors[1], new RegExp(`${form}\\.clearErrors\\(\\)`));
    }

    function action(name) {
        const start = newsletters.indexOf(`function ${name}(`);
        const end = newsletters.indexOf('\nfunction ', start + 1);

        assert.notEqual(start, -1, `missing ${name}()`);
        return newsletters.slice(start, end === -1 ? newsletters.length : end);
    }

    for (const name of ['saveCampaign', 'saveSubscriber']) {
        assert.match(action(name), /onSuccess:[\s\S]*?clearErrors\(\)/);
    }
});

test('the send review announces a refused confirmation', () => {
    const review = source('../../resources/js/pages/NewsletterCampaignReview.vue');

    assert.match(review, /errors\.review/);
    assert.match(review, /<p v-if="sendError" role="alert"/);
});

test('platform admin exposes delivery health as unavailable without blocking other sections', () => {
    const platformAdmin = source('../../resources/js/pages/PlatformAdmin.vue');

    assert.match(platformAdmin, /deliveryHealth: DeliveryHealth \| null/);
    assert.match(platformAdmin, /<section v-else-if="deliveryHealth"/);
    assert.match(platformAdmin, /<output v-else/);
});

test('workspace shell exposes a localized skip link and keeps header outside main', () => {
    const inset = source('../../resources/js/components/ui/sidebar/SidebarInset.vue');
    const shell = source('../../resources/js/pages/Workspaces/WorkspaceShell.vue');
    const en = JSON.parse(source('../../resources/js/shared/i18n/messages/en.json'));
    const es = JSON.parse(source('../../resources/js/shared/i18n/messages/es.json'));
    const sharedCss = source('../../../../shared/assets/brand/accessibility.css');

    assert.doesNotMatch(inset, /<main\b/, 'SidebarInset must not render a <main> landmark');
    assert.match(inset, /<div\b[\s\S]*data-slot="sidebar-inset"/);
    assert.match(inset, /peer-data-\[variant=inset\]/);

    const skipLinkIndex = shell.indexOf('href="#main-content"');
    const productRailIndex = shell.indexOf('<ProductRail');
    const headerCloseIndex = shell.indexOf('</header>');
    const mainOpenIndex = shell.indexOf('<main');

    assert.notEqual(skipLinkIndex, -1, 'WorkspaceShell must render a skip link to #main-content');
    assert.ok(skipLinkIndex < productRailIndex, 'Skip link must precede ProductRail');
    assert.match(
        shell,
        /<a\b[^>]*class="skip-link"[^>]*href="#main-content"[^>]*>\{\{\s*t\('common\.navigation\.skipToMain'\)\s*\}\}<\/a>/,
    );
    assert.equal(shell.match(/<main\b/g)?.length, 1, 'WorkspaceShell must render exactly one <main> landmark');
    assert.match(shell, /<main\b[^>]*\bid="main-content"[^>]*\btabindex="-1"/);
    assert.ok(headerCloseIndex !== -1 && headerCloseIndex < mainOpenIndex, '<header> must close before <main> opens');

    assert.equal(en.navigation.skipToMain, 'Skip to main content');
    assert.equal(es.navigation.skipToMain, 'Ir al contenido principal');
    assert.match(sharedCss, /\.skip-link\s*\{/);
    assert.match(sharedCss, /\.skip-link:focus\b[\s\S]*\.skip-link:focus-visible\s*\{/);
});

test('sidebar primitives expose expanded state and controls linkage without permanent hover fill', () => {
    const provider = source('../../resources/js/components/ui/sidebar/SidebarProvider.vue');
    const utils = source('../../resources/js/components/ui/sidebar/utils.ts');
    const sidebar = source('../../resources/js/components/ui/sidebar/Sidebar.vue');
    const trigger = source('../../resources/js/components/ui/sidebar/SidebarTrigger.vue');

    assert.match(utils, /\bsidebarId: string;/);
    assert.match(provider, /\bconst sidebarId = useId\(\);/);
    assert.match(provider, /provideSidebarContext\(\{[\s\S]*?\bsidebarId\b[\s\S]*?\}\)/);
    assert.equal(sidebar.match(/:id="sidebarId"/g)?.length, 3);
    assert.match(trigger, /:aria-controls="sidebarId"/);
    assert.match(trigger, /:aria-expanded="isMobile \? openMobile : open"/);
    assert.match(trigger, /aria-expanded:bg-transparent/);
});

test('weekly publishing calendar exposes ARIA grid roles and forced-colors-safe inset focus ring', () => {
    const calendar = source('../../resources/js/features/social/components/PublishingWeekCalendar.vue');

    assert.match(calendar, /<table\b[^>]*\brole="grid"/);
    assert.match(calendar, /<thead\b[^>]*\brole="rowgroup"/);
    assert.match(calendar, /<tbody\b[^>]*\brole="rowgroup"/);
    assert.match(calendar, /<tr\b[\s\S]*?\brole="row"/);
    assert.match(calendar, /<th\b[^>]*\brole="columnheader"/);
    assert.match(calendar, /<th\b[\s\S]*?\brole="rowheader"/);
    assert.match(calendar, /<td\b[\s\S]*?\brole="gridcell"/);
    assert.match(
        calendar,
        /focus-visible:z-20 focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset focus-visible:outline-2 focus-visible:outline-solid focus-visible:-outline-offset-2 focus-visible:outline-transparent/,
    );
});

test('workspace tour dialog links title and description via stable IDs with fallback label', () => {
    const tour = source('../../resources/js/components/dashboard/WorkspaceTour.vue');

    assert.match(tour, /\bconst tourId = useId\(\);/);
    assert.match(tour, /title\.id = titleId;/);
    assert.match(tour, /description\.id = descriptionId;/);
    assert.match(tour, /wrapper\.setAttribute\('aria-labelledby', titleId\)/);
    assert.match(tour, /wrapper\.setAttribute\('aria-describedby', descriptionId\)/);
    assert.match(tour, /wrapper\.setAttribute\('aria-label', t\('dashboard\.tour\.launch'\)\)/);
});

test('error page sets an escaped localized title and app.html defines a fallback inertia title', () => {
    const errorPage = source('../../resources/js/pages/Error.vue');
    const rootHtml = source('../../resources/views/app.html');

    assert.match(errorPage, /import \{ Head, Link, usePage \} from '@inertiajs\/vue3';/);
    assert.match(errorPage, /import \{ escapeHeadText \} from '@\/lib\/head-text';/);
    assert.match(errorPage, /<Head><title>\{\{ escapeHeadText\(pageTitle\) \}\}<\/title><\/Head>/);
    assert.match(rootHtml, /<title inertia>Profile Tailors Hub<\/title>/);
});
