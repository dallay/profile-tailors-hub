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
    const mediaLibrary = source('../../resources/js/modules/social/presentation/components/MediaLibrary.vue');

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

    const preferences = source('../../resources/js/modules/social/presentation/components/PublishingPreferences.vue');
    assert.match(preferences, /<FieldLabel\s+id="posting-time-zone-label"\s+for="posting-time-zone"/);
    assert.match(preferences, /id="posting-time-zone"[\s\S]*?aria-labelledby="posting-time-zone-label"/);
});

test('posting schedule add buttons use unique IDs and focus the visible button on errors', () => {
    const preferences = source('../../resources/js/modules/social/presentation/components/PublishingPreferences.vue');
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

function parseCssBlock(css, selector) {
    const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    const match = css.match(new RegExp(`${escaped}\\s*\\{([^}]*)\\}`));
    assert.ok(match, `expected CSS block for ${selector}`);

    const tokens = {};
    for (const [, name, value] of match[1].matchAll(/(--[a-z0-9-]+)\s*:\s*([^;]+);/gi)) {
        tokens[name] = value.trim();
    }
    return tokens;
}

function resolveTokenValue(name, tokens, seen = new Set()) {
    assert.ok(!seen.has(name), `cyclic CSS variable reference: ${name}`);
    const raw = tokens[name];
    assert.ok(raw, `missing CSS variable ${name}`);
    const ref = raw.match(/^var\((--[a-z0-9-]+)\)$/i);
    if (!ref) return raw;
    seen.add(name);
    return resolveTokenValue(ref[1], tokens, seen);
}

function oklchToRelativeLuminance(value) {
    const match = value.match(/^oklch\(\s*([0-9.]+)\s+([0-9.]+)\s+([0-9.]+)\s*\)$/i);
    assert.ok(match, `expected oklch() color, received: ${value}`);

    const L = Number(match[1]);
    const C = Number(match[2]);
    const hRad = (Number(match[3]) * Math.PI) / 180;
    const a = C * Math.cos(hRad);
    const b = C * Math.sin(hRad);

    const l_ = L + 0.3963377774 * a + 0.2158037573 * b;
    const m_ = L - 0.1055613458 * a - 0.0638541728 * b;
    const s_ = L - 0.0894841775 * a - 1.291485548 * b;

    const l = l_ ** 3;
    const m = m_ ** 3;
    const s = s_ ** 3;

    const clamp = (channel) => Math.min(1, Math.max(0, channel));
    const r = clamp(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s);
    const g = clamp(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s);
    const bl = clamp(-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s);

    return 0.2126 * r + 0.7152 * g + 0.0722 * bl;
}

function contrastRatio(first, second) {
    const l1 = oklchToRelativeLuminance(first);
    const l2 = oklchToRelativeLuminance(second);
    return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
}

test('shared brand theme and accessibility tokens satisfy WCAG 2.2 AA contrast in light and dark modes', () => {
    const themeCss = source('../../../../shared/assets/brand/theme.css');
    const accessibilityCss = source('../../../../shared/assets/brand/accessibility.css');
    const tokensJson = JSON.parse(source('../../../../shared/assets/brand/tokens.json'));

    const lightTheme = parseCssBlock(themeCss, ':root');
    const darkTheme = parseCssBlock(themeCss, '.dark');
    const lightAccessibility = parseCssBlock(accessibilityCss, ':root');
    const darkAccessibility = parseCssBlock(accessibilityCss, '.dark');
    const accessibilityThemeInline = parseCssBlock(accessibilityCss, '@theme inline');

    assert.equal(lightAccessibility['--brand-action'], 'var(--primary)');
    assert.equal(lightAccessibility['--brand-focus'], 'var(--primary)');
    assert.equal(accessibilityThemeInline['--color-brand-action'], 'var(--brand-action)');
    assert.equal(accessibilityThemeInline['--color-brand-focus'], 'var(--brand-focus)');

    for (const [key, value] of Object.entries(tokensJson.light)) {
        assert.equal(lightTheme[`--${key}`], value, `tokens.json light.${key} should match theme.css`);
    }
    for (const [key, value] of Object.entries(tokensJson.dark)) {
        assert.equal(darkTheme[`--${key}`], value, `tokens.json dark.${key} should match theme.css`);
    }

    const modes = {
        light: { ...lightTheme, ...lightAccessibility },
        dark: { ...lightTheme, ...lightAccessibility, ...darkTheme, ...darkAccessibility },
    };

    const textPairs = [
        ['--foreground', '--background'],
        ['--card-foreground', '--card'],
        ['--popover-foreground', '--popover'],
        ['--primary-foreground', '--primary'],
        ['--brand-on-primary', '--brand-action'],
        ['--secondary-foreground', '--secondary'],
        ['--accent-foreground', '--accent'],
        ['--muted-foreground', '--muted'],
        ['--muted-foreground', '--background'],
        ['--destructive-foreground', '--destructive'],
        ['--brand-destructive-text', '--background'],
        ['--brand-destructive-text', '--card'],
        ['--brand-red-text', '--background'],
        ['--brand-red-text', '--card'],
    ];

    const nonTextPairs = {
        light: [
            ['--input', '--background'],
            ['--input', '--card'],
            ['--ring', '--background'],
            ['--ring', '--card'],
            ['--ring', '--muted'],
            ['--sidebar-ring', '--sidebar'],
            ['--brand-focus', '--background'],
            ['--brand-focus', '--card'],
        ],
        dark: [
            ['--input', '--background'],
            ['--input', '--card'],
            ['--input', '--popover'],
            ['--ring', '--background'],
            ['--ring', '--card'],
            ['--ring', '--popover'],
            ['--sidebar-ring', '--sidebar'],
            ['--brand-focus', '--background'],
            ['--brand-focus', '--card'],
        ],
    };

    for (const mode of ['light', 'dark']) {
        const tokens = modes[mode];
        for (const [fg, bg] of textPairs) {
            const ratio = contrastRatio(resolveTokenValue(fg, tokens), resolveTokenValue(bg, tokens));
            assert.ok(ratio >= 4.5, `${mode} text pair ${fg} on ${bg} must reach 4.5:1 (got ${ratio.toFixed(2)}:1)`);
        }
        for (const [indicator, surface] of nonTextPairs[mode]) {
            const ratio = contrastRatio(resolveTokenValue(indicator, tokens), resolveTokenValue(surface, tokens));
            assert.ok(
                ratio >= 3.0,
                `${mode} non-text pair ${indicator} on ${surface} must reach 3.0:1 (got ${ratio.toFixed(2)}:1)`,
            );
        }
    }
});

// WCAG 1.4.11 asks 3:1 of what identifies a control (--input, --ring), not of dividers and card edges.
// Raising these to 3:1 outlines every surface; the ceiling keeps them hairlines. See docs/brand/README.md.
test('decorative borders stay visible hairlines in light and dark modes', () => {
    const themeCss = source('../../../../shared/assets/brand/theme.css');

    for (const [mode, selector] of [
        ['light', ':root'],
        ['dark', '.dark'],
    ]) {
        const tokens = parseCssBlock(themeCss, selector);
        for (const [border, surface] of [
            ['--border', '--background'],
            ['--border', '--card'],
            ['--sidebar-border', '--sidebar'],
        ]) {
            const ratio = contrastRatio(tokens[border], tokens[surface]);
            assert.ok(
                ratio >= 1.1 && ratio <= 2,
                `${mode} ${border} on ${surface} must stay between 1.1:1 and 2:1 (got ${ratio.toFixed(2)}:1)`,
            );
        }
    }
});

test('the shell header separator is vertically centred', () => {
    const shell = source('../../resources/js/pages/Workspaces/WorkspaceShell.vue');
    assert.match(shell, /<Separator\s+class="[^"]*data-\[orientation=vertical\]:self-center/);
});

test('unavailable calendar dates use accessible destructive text with strikethrough', () => {
    const trigger = source('../../resources/js/components/ui/calendar/CalendarCellTrigger.vue');

    assert.match(trigger, /data-\[unavailable\]:text-brand-destructive-text/);
    assert.match(trigger, /data-\[unavailable\]:line-through/);
    assert.doesNotMatch(trigger, /data-\[unavailable\]:text-destructive-foreground/);
});

test('marketing templates and styles bind CTAs and focus rings to brand-action and brand-focus', () => {
    const marketingFiles = [
        '../../../../apps/marketing/src/components/Nav.astro',
        '../../../../apps/marketing/src/components/Hero.astro',
        '../../../../apps/marketing/src/components/WorkspacePreview.astro',
        '../../../../apps/marketing/src/components/ThemeToggle.astro',
        '../../../../apps/marketing/src/components/FinalCta.astro',
        '../../../../apps/marketing/src/components/LanguageSwitcher.astro',
        '../../../../apps/marketing/src/components/consent/ConsentBanner.astro',
        '../../../../apps/marketing/src/styles/global.css',
    ];

    for (const path of marketingFiles) {
        const content = source(path);
        assert.doesNotMatch(
            content,
            /\bbg-accent(?:\/\d+)?\b/,
            `${path} must use bg-brand-action instead of bg-accent`,
        );
        assert.doesNotMatch(
            content,
            /\boutline-accent\b/,
            `${path} must use outline-brand-focus instead of outline-accent`,
        );
        assert.doesNotMatch(
            content,
            /\baccent-accent\b/,
            `${path} must use accent-brand-action instead of accent-accent`,
        );
        assert.doesNotMatch(
            content,
            /var\(--(?:color-)?accent\b/,
            `${path} must use --brand-action or --brand-focus instead of --accent`,
        );
    }

    const sharedCss = source('../../../../shared/assets/brand/accessibility.css');
    const globalCss = source('../../../../apps/marketing/src/styles/global.css');
    assert.match(sharedCss, /\.skip-link\s*\{[\s\S]*?background:\s*var\(--brand-action\)/);
    assert.match(
        sharedCss,
        /\.skip-link:focus\b[\s\S]*?\.skip-link:focus-visible\s*\{[\s\S]*?outline:\s*2px solid var\(--brand-focus\)/,
    );
    assert.match(globalCss, /::selection\s*\{[\s\S]*?background-color:\s*var\(--brand-action\)/);
    assert.match(globalCss, /:focus-visible\s*\{[\s\S]*?outline:\s*2px solid var\(--brand-focus\)/);
});

test('month calendar cells use opaque surface backgrounds over the grid border container', () => {
    const cell = source('../../resources/js/modules/social/presentation/components/MonthDayCell.vue');

    assert.match(cell, /inCurrentMonth && 'bg-background'/);
    assert.match(cell, /!inCurrentMonth && 'bg-muted'/);
    assert.doesNotMatch(cell, /\bbg-muted\/\d+\b/);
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
    const calendar = source('../../resources/js/modules/social/presentation/components/PublishingWeekCalendar.vue');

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
