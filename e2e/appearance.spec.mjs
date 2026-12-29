import {expect, test} from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";
import {verifyWorkspaceTour} from "./fixtures/guided-tour.mjs";
import {enroll} from "./fixtures/pt-hub.mjs";

test("auth pages inherit browser language and system theme without showing controls", async ({
                                                                                                 browser,
                                                                                                 baseURL,
                                                                                             }) => {
    const context = await browser.newContext({baseURL, locale: "es-ES", colorScheme: "dark"});
    try {
        const page = await context.newPage();
        for (const [path, heading] of [
            ["/login", /Iniciar sesión/],
            ["/register", /Crear una cuenta/],
            ["/forgot-password", /contraseña/i],
        ]) {
            await page.goto(path);
            await expect(page.getByRole("heading", {name: heading})).toBeVisible();
            await expect(page.locator("html")).toHaveAttribute("lang", "es");
            await expect(page.locator("html")).toHaveClass(/\bdark\b/);
            await expect(page.getByRole("button", {name: "Cambiar tema"})).toHaveCount(0);
            await expect(page.getByRole("button", {name: "Visita guiada"})).toHaveCount(0);
            await expect(page.getByRole("dialog")).toHaveCount(0);
            await expect(page.getByRole("button", {name: "Idioma: ES", exact: true})).toHaveCount(0);
        }
        await page.emulateMedia({colorScheme: "light"});
        await expect(page.locator("html")).not.toHaveClass(/\bdark\b/);
    } finally {
        await context.close();
    }
});

test("landing preferences reach auth even when local storage is on a different origin", async ({
                                                                                                   browser,
                                                                                                   baseURL,
                                                                                               }) => {
    const context = await browser.newContext({baseURL, locale: "es-ES", colorScheme: "dark"});
    try {
        const page = await context.newPage();
        await page.setViewportSize({width: 390, height: 844});
        await page.goto(process.env.MARKETING_SMOKE_URL);
        expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(
            390,
        );
        const themeMenu = page.locator("[data-theme-menu]");
        await themeMenu.locator("summary").click();
        await themeMenu.getByRole("radio", {name: /System/}).check();
        await themeMenu.getByRole("radio", {name: "Light", exact: true}).check();
        await page.goto("/login");
        await expect(page.getByRole("heading", {name: "Sign in"})).toBeVisible();
        await expect(page.locator("html")).not.toHaveClass(/\bdark\b/);
        expect(await page.evaluate(() => localStorage.getItem("theme"))).toBeNull();

        await page.goto(process.env.MARKETING_SMOKE_URL);
        const languageMenu = page.locator("[data-language-menu]");
        await languageMenu.locator("summary").click();
        await languageMenu.getByRole("link", {name: "ES — Switch to Spanish"}).click();
        await expect(page.locator("html")).toHaveAttribute("lang", "es");
        await themeMenu.locator("summary").click();
        await themeMenu.getByRole("radio", {name: /Sistema/}).check();
        await page.emulateMedia({colorScheme: "light"});
        await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
        await page.emulateMedia({colorScheme: "dark"});
        await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
        await page.goto("/register");
        await expect(page.getByRole("heading", {name: "Crear una cuenta"})).toBeVisible();
        await expect(page.locator("html")).toHaveClass(/\bdark\b/);
    } finally {
        await context.close();
    }
});

test("a queued theme event cannot replace a newer theme selection", async ({context, page}) => {
    await page.emulateMedia({colorScheme: "light", reducedMotion: "reduce"});
    await page.goto("/login");
    const secondTab = await context.newPage();
    await secondTab.goto("/login");
    await expect(page.getByRole("heading", {name: "Sign in"})).toBeVisible();
    await expect(secondTab.getByRole("heading", {name: "Sign in"})).toBeVisible();
    const root = page.locator("html");
    await expect(root).toHaveAttribute("data-theme-mode", "system");

    await secondTab.evaluate(() => localStorage.setItem("theme", "dark"));
    await expect(root).toHaveAttribute("data-theme-mode", "dark");

    await page.evaluate(() => {
        localStorage.setItem("theme", "light");
        // Replay the delayed notification after the newer write is already visible to both tabs.
        window.dispatchEvent(
            new StorageEvent("storage", {
                key: "theme",
                newValue: "dark",
                storageArea: localStorage,
            }),
        );
    });
    await expect(root).toHaveAttribute("data-theme-mode", "light");
    await expect(secondTab.locator("html")).toHaveAttribute("data-theme-mode", "light");
});

test("workspace tour works once and theme changes preserve the selected language", async ({
                                                                                              page,
                                                                                          }) => {
    await page.emulateMedia({colorScheme: "light", reducedMotion: "no-preference"});
    await enroll(page, {
        name: "Theme Preview",
        email: "theme-preview@example.test",
        showTour: true,
    });
    await verifyWorkspaceTour(page);
    await page.goto("/workspaces");
    await verifyBrandMark(page, 'img[src="/brand/app-icon.svg"]');
    await expectBrandAvatarContrast(page);
    await captureBrand(page, "after-hub-workspaces-light");
    const createWorkspace = page.getByRole("button", {name: "New workspace", exact: true});
    const target = await createWorkspace.elementHandle();
    await page.evaluate((target) => {
        const original = document.startViewTransition.bind(document);
        window.themeTransitionCalls = 0;
        document.startViewTransition = (update) => {
            window.themeTransitionCalls += 1;
            return original(async () => {
                await update();
                window.themeSnapshotColors = {
                    foreground: getComputedStyle(target).color,
                    background: getComputedStyle(target).backgroundColor,
                    // No component color interpolation should enter the new-theme snapshot.
                    transitions: target.getAnimations().map((animation) => animation.transitionProperty),
                };
            });
        };
        document.addEventListener("animationstart", (event) => {
            if (event.pseudoElement === "::view-transition-new(root)") {
                document.documentElement.dataset.observedThemeWipe = event.animationName;
            }
        });
    }, target);
    const root = page.locator("html");
    await page.getByRole("button", {name: "Change theme"}).click();
    await page.getByRole("menuitemradio", {name: "Dark"}).click();
    await expect(root).toHaveAttribute("data-observed-theme-wipe", "theme-wipe");
    const captured = await page.evaluate(() => window.themeSnapshotColors);
    expect(captured).not.toBeNull();
    expect(captured.transitions).not.toContain("color");
    expect(captured.transitions).not.toContain("background-color");
    await expect(root).not.toHaveAttribute("data-theme-transition");
    const finalPalette = await createWorkspace.evaluate((target) => {
        const style = getComputedStyle(target);
        return {foreground: style.color, background: style.backgroundColor};
    });
    expect(captured).toMatchObject(finalPalette);
    await verifyBrandMark(page, 'img[src="/brand/app-icon.svg"]');
    await expectBrandAvatarContrast(page);
    await captureBrand(page, "after-hub-workspaces-dark");
    const languageButton = page.getByRole("button", {name: "Language: EN", exact: true});
    const languageButtonBounds = process.env.SAAS_SCREENSHOT_DIR
        ? await languageButton.boundingBox()
        : null;
    await languageButton.click();
    await expect(page.getByRole("menu")).toBeVisible();
    await expect(
        page.getByRole("menuitemradio", {name: "English EN", exact: true}),
    ).toHaveAttribute("aria-checked", "true");
    const proposedLanguage = page.getByRole("menuitemradio", {name: "Español ES", exact: true});
    await expect(proposedLanguage).toHaveAttribute("aria-checked", "false");
    if (languageButtonBounds) {
        const x = Math.max(0, languageButtonBounds.x - 132);
        await page.screenshot({
            path: process.env.SAAS_SCREENSHOT_DIR + "/after.png",
            animations: "disabled",
            clip: {x, y: 0, width: Math.min(240, page.viewportSize().width - x), height: 165},
        });
    }
    await proposedLanguage.click();
    await expect(page.getByRole("menu")).toBeHidden();
    await expect(page.getByRole("button", {name: "Idioma: ES", exact: true})).toBeFocused();
    await expect(page.getByRole("heading", {name: "Espacios de trabajo"})).toBeVisible();
    expect(await page.evaluate(() => window.themeTransitionCalls)).toBe(1);
    await page.reload();
    await expect(root).toHaveAttribute("lang", "es");
    await expect(root).toHaveClass(/dark/);
    await page.emulateMedia({colorScheme: "light", reducedMotion: "reduce"});
    await page.getByRole("button", {name: "Cambiar tema"}).click();
    await page.getByRole("menuitemradio", {name: "Sistema"}).click();
    await expect(root).not.toHaveClass(/dark/);
    await page.emulateMedia({colorScheme: "dark", reducedMotion: "reduce"});
    await expect(root).toHaveClass(/dark/);
});

async function verifyBrandMark(page, selector) {
    const image = page.locator(selector).filter({visible: true}).first();
    await expect(image).toBeVisible();
    await expect.poll(() => image.evaluate((img) => img.complete && img.naturalWidth > 0)).toBe(true);
    const primary = await page.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue("--primary").trim());
    // Brand v3.2+: deeper red in light mode, a lighter one in dark mode, both with white text.
    expect(primary).toMatch(/oklch\((54\.5% \.205|57\.5% \.2) 25\)/);
}

async function expectBrandAvatarContrast(page) {
    await expect(page.locator('[data-slot="avatar-fallback"]')).toBeVisible();
    const accessibility = await new AxeBuilder({page})
        .include('[data-slot="avatar-fallback"]')
        .withRules(["color-contrast"])
        .analyze();
    expect(accessibility.violations).toEqual([]);
}

async function captureBrand(page, name) {
    if (process.env.SAAS_SCREENSHOT_DIR) {
        await page.evaluate(() => document.fonts.ready);
        await page.screenshot({path: process.env.SAAS_SCREENSHOT_DIR + '/' + name + '.png', animations: 'disabled'});
    }
}

test("brand identity keeps the approved mark and primary on auth pages", async ({page}) => {
    await page.emulateMedia({colorScheme: "light", reducedMotion: "reduce"});
    await page.goto("/login");
    await expect(page.getByRole("heading", {name: "Sign in"})).toBeVisible();
    await verifyBrandMark(page, 'img[src="/brand/isotype.svg"]');
    await captureBrand(page, 'after-hub-login-light');
    await page.emulateMedia({colorScheme: "dark"});
    await expect(page.locator("html")).toHaveClass(/\bdark\b/);
    await verifyBrandMark(page, 'img[src="/brand/isotype.svg"]');
    await captureBrand(page, 'after-hub-login-dark');
});
