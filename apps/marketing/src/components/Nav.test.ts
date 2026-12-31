// @vitest-environment node

import {experimental_AstroContainer as AstroContainer} from "astro/container";
import {describe, expect, it, vi} from "vitest";
import {useTranslations} from "../i18n/utils";
import AcceptableUsePage from "../pages/_AcceptableUsePage.astro";
import AccessibilityPage from "../pages/_AccessibilityPage.astro";
import ChangelogDetailPage from "../pages/_ChangelogDetailPage.astro";
import ChangelogIndexPage from "../pages/_ChangelogIndexPage.astro";
import CookiePolicyPage from "../pages/_CookiePolicyPage.astro";
import HomePage from "../pages/_HomePage.astro";
import PrivacyPolicyPage from "../pages/_PrivacyPolicy.astro";
import TermsPage from "../pages/_TermsPage.astro";
import {GET as getEnglishRss} from "../pages/changelog/rss.xml";
import {GET as getSpanishRss} from "../pages/es/changelog/rss.xml";
import Nav from "./Nav.astro";

vi.mock("astro:content", () => ({
    getCollection: async () => [],
    render: async () => ({
        Content: Object.assign(() => "", {isAstroComponentFactory: true}),
    }),
}));

describe("Nav language switch accessibility", () => {
    it.each([
        {locale: "en", code: "ES", language: "Spanish", name: "ES — Switch to Spanish"},
        {locale: "es", code: "EN", language: "Inglés", name: "EN — Cambiar a inglés"},
    ] as const)(
        "includes the visible language code exactly once in the accessible name for $locale",
        async ({locale, code, language, name}) => {
            const container = await AstroContainer.create();
            const t = useTranslations(locale);
            const langHref = locale === "en" ? "/es/" : "/";
            const result = await container.renderToString(Nav, {
                props: {
                    locale,
                    langSwitch: t.nav.langSwitch,
                    langHref,
                    langLabel: t.nav.langSwitchLabel,
                },
            });
            const link = result.match(new RegExp(`<a[^>]*href="${langHref}"[^>]*>(.*?)</a>`, "s"));
            const accessibleName = link?.[0].match(/aria-label="([^"]*)"/)?.[1];

            const visibleLabels = [...(link?.[1].matchAll(/<span[^>]*>([^<]+)<\/span>/g) ?? [])].map((match) =>
                match[1].trim(),
            );
            expect(visibleLabels).toEqual([language, code]);
            expect(accessibleName?.toLocaleLowerCase(locale)).toContain(language.toLocaleLowerCase(locale));
            expect(accessibleName).toBe(name);
            expect(accessibleName).toContain(code);
            expect(accessibleName).toMatch(new RegExp(`^${code}\\b`));
            expect(accessibleName?.match(new RegExp(`\\b${code}\\b`, "g"))).toHaveLength(1);
        },
    );
});

describe("changelog index", () => {
    it.each([
        {locale: "en", message: "No updates have been published yet."},
        {locale: "es", message: "Aún no se han publicado novedades."},
    ])(
        "renders a visible initial empty state in $locale without JavaScript",
        async ({locale, message}) => {
            const container = await AstroContainer.create();
            const html = await container.renderToString(ChangelogIndexPage, {props: {locale}});
            const emptyState = html.match(/<p\b[^>]*\bdata-changelog-empty\b[^>]*>[^<]*<\/p>/);

            expect(emptyState?.[0]).toContain(message);
            expect(emptyState?.[0]).not.toMatch(/\bhidden\b/);
        },
    );

    it.each([
        {locale: "en", path: "/changelog/", label: "Changelog"},
        {locale: "es", path: "/es/changelog/", label: "Cambios"},
    ])("renders the footer changelog link in $locale", async ({locale, path, label}) => {
        const container = await AstroContainer.create();
        const html = await container.renderToString(ChangelogIndexPage, {props: {locale}});
        const footer = html.match(/<footer\b[^>]*>[\s\S]*?<\/footer>/)?.[0];

        expect(footer).toMatch(new RegExp(`<a\\b[^>]*href="${path}"[^>]*>\\s*${label}\\s*<\\/a>`));
    });

    it.each([
        {
            locale: "en",
            endpoint: getEnglishRss,
            path: "/changelog/rss.xml",
            title: "Product Changelog — Profile Tailors",
        },
        {
            locale: "es",
            endpoint: getSpanishRss,
            path: "/es/changelog/rss.xml",
            title: "Registro de cambios — Profile Tailors",
        },
    ])("advertises the RSS channel title in $locale", async ({locale, endpoint, path, title}) => {
        const container = await AstroContainer.create();
        const html = await container.renderToString(ChangelogIndexPage, {props: {locale}});
        const res = await endpoint({site: new URL("https://profiletailors.com")} as never);
        const rss = await res.text();
        const alternate = html.match(/<link\b[^>]*type="application\/rss\+xml"[^>]*>/)?.[0];

        expect(rss).toContain(`<title>${title}</title>`);
        expect(alternate).toContain(`title="${title}"`);
        expect(alternate).toContain(`href="https://profiletailors.com${path}"`);
    });
});

describe("marketing landmarks and localized skip links", () => {
    const sampleEntry = {
        id: "en/sample-release",
        collection: "changelog",
        data: {
            title: "Sample release",
            summary: "A concise release summary for landmark testing.",
            date: "2026-04-01",
            slug: "sample-release",
            locale: "en",
            categories: ["feature"],
        },
    };

    const pages = [
        {name: "home", component: HomePage, extraProps: {}},
        {name: "acceptable-use", component: AcceptableUsePage, extraProps: {}},
        {name: "accessibility", component: AccessibilityPage, extraProps: {}},
        {name: "terms", component: TermsPage, extraProps: {}},
        {name: "privacy", component: PrivacyPolicyPage, extraProps: {}},
        {name: "cookies", component: CookiePolicyPage, extraProps: {}},
        {name: "changelog-index", component: ChangelogIndexPage, extraProps: {}},
        {
            name: "changelog-detail",
            component: ChangelogDetailPage,
            extraProps: {entry: sampleEntry, previousEntry: null, nextEntry: null},
        },
    ] as const;

    it.each(
        pages.flatMap((page) => [
            {...page, locale: "en" as const, expectedSkip: "Skip to main content"},
            {...page, locale: "es" as const, expectedSkip: "Ir al contenido principal"},
        ]),
    )(
        "$name ($locale) renders localized skip link and keeps <nav> before <main id=\"main-content\">",
        async ({component, extraProps, locale, expectedSkip}) => {
            const container = await AstroContainer.create();
            const html = await container.renderToString(component, {
                props: {locale, ...extraProps},
            });

            const skipLink = html.match(/<a\b[^>]*class="skip-link"[^>]*>([\s\S]*?)<\/a>/);
            expect(skipLink?.[0]).toContain('href="#main-content"');
            expect(skipLink?.[1]?.trim()).toBe(expectedSkip);

            const mainMatches = html.match(/<main\b[^>]*>/g) ?? [];
            expect(mainMatches).toHaveLength(1);
            expect(mainMatches[0]).toContain('id="main-content"');
            expect(mainMatches[0]).toContain('tabindex="-1"');

            const navCloseIndex = html.indexOf("</nav>");
            const mainOpenIndex = html.indexOf("<main");
            expect(navCloseIndex).toBeGreaterThan(-1);
            expect(mainOpenIndex).toBeGreaterThan(navCloseIndex);

            const mainContent = html.match(/<main\b[^>]*>([\s\S]*?)<\/main>/)?.[1] ?? "";
            expect(mainContent).not.toMatch(/<nav\b/);
        },
    );
});
