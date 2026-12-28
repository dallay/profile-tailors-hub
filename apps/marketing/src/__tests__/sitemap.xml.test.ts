import {describe, expect, it} from "vitest";
import {isSitemapUrl} from "../lib/sitemap-policy";

const site = "https://profiletailors.com";

describe("sitemap publication policy", () => {
    it.each(["/", "/es/", "/changelog/", "/es/changelog/2026-10-09-workspace-shortlinks-and-click-analytics/", "/accessibility/"])(
        "includes public canonical route %s", (route) => expect(isSitemapUrl(`${site}${route}`)).toBe(true),
    );
    it.each(["/privacy/", "/es/terms/", "/cookies/", "/es/acceptable-use/"])(
        "includes legal route %s only after publication approval", (route) => {
            expect(isSitemapUrl(`${site}${route}`, false)).toBe(false);
            expect(isSitemapUrl(`${site}${route}`, true)).toBe(true);
        },
    );
    it.each(["/login/", "/api/", "/preview/", "/changelog.json", "/changelog/rss.xml", "/design.md"])(
        "excludes non-page or non-public route %s", (route) => expect(isSitemapUrl(`${site}${route}`)).toBe(false),
    );
});
