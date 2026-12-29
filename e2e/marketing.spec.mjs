import {expect, test} from "@playwright/test";

test(
    "marketing preference menus update the theme and navigate between languages",
    async ({page}) => {
        await page.goto(process.env.MARKETING_SMOKE_URL);

        const themeMenu = page.locator("[data-theme-menu]");
        const themeTrigger = themeMenu.locator("summary");
        await themeTrigger.click();
        await themeMenu.getByRole("radio", {name: /System/}).check();
        await expect(page.locator("html")).toHaveAttribute("data-theme-mode", "system");
        await themeMenu.getByRole("radio", {name: "Light", exact: true}).check();
        await expect(page.locator("html")).toHaveAttribute("data-theme-mode", "light");
        await themeMenu.getByRole("radio", {name: "Dark", exact: true}).check();
        await expect(page.locator("html")).toHaveAttribute("data-theme-mode", "dark");
        await expect(page.locator("html")).toHaveCSS("color-scheme", "dark");
        await themeTrigger.press("Escape");
        await expect(themeMenu).not.toHaveAttribute("open", "");

        const languageMenu = page.locator("[data-language-menu]");
        await page.setViewportSize({width: 320, height: 720});
        await themeTrigger.click();
        await languageMenu.locator("summary").click();
        await expect(themeMenu).not.toHaveAttribute("open", "");
        const languagePanel = languageMenu.locator('[role="group"]');
        await expect(languagePanel).toBeVisible();
        const panelBounds = await languagePanel.boundingBox();
        if (!panelBounds) throw new Error("The language menu has no rendered bounds.");
        expect(panelBounds.x).toBeGreaterThanOrEqual(0);
        expect(panelBounds.x + panelBounds.width).toBeLessThanOrEqual(320);
        expect(await page.locator("html").evaluate((root) => root.scrollWidth)).toBeLessThanOrEqual(320);

        const spanishLink = languageMenu.getByRole("link", {name: "ES — Switch to Spanish"});
        await expect(spanishLink).toHaveAttribute("href", "/es/");
        await spanishLink.click();

        await expect(page).toHaveURL(/\/es\/$/);
        await expect(page.locator("html")).toHaveAttribute("lang", "es");
        await expect(page.locator("html")).toHaveAttribute("data-theme-mode", "dark");

        const spanishThemeMenu = page.locator("[data-theme-menu]");
        await spanishThemeMenu.locator("summary").click();
        await expect(spanishThemeMenu.getByRole("radio", {name: "Oscuro"})).toBeVisible();
        await expect(page.locator("[data-language-menu] summary")).toHaveAttribute(
            "aria-label",
            "Idioma: ES",
        );
    },
);

test("marketing hero keeps the idea preview local in English and Spanish", async ({page}) => {
    const waitlistRequests = [];
    page.on("request", (request) => {
        if (new URL(request.url()).pathname.includes("/api/waitlists/")) {
            waitlistRequests.push(request.url());
        }
    });

    await page.setViewportSize({width: 390, height: 844});
    await page.goto(process.env.MARKETING_SMOKE_URL);
    await expect(page.locator("main > section")).toHaveCount(6);
    const englishDemo = page.locator("[data-idea-demo]");
    const englishInput = englishDemo.getByRole("textbox", {name: "Try an idea"});
    const englishButton = englishDemo.locator('[data-idea-demo-form] button[type="submit"]');
    const cookieBanner = page.getByTestId("consent-banner");
    for (const viewport of [
        {width: 390, height: 844},
        {width: 1024, height: 768},
        {width: 320, height: 720},
    ]) {
        await page.setViewportSize(viewport);
        if (await cookieBanner.isVisible()) {
            const [inputBounds, buttonBounds, bannerBounds] = await Promise.all([
                englishInput.boundingBox(),
                englishButton.boundingBox(),
                cookieBanner.boundingBox(),
            ]);
            if (!inputBounds || !buttonBounds || !bannerBounds) {
                throw new Error("The demo or cookie banner has no bounds.");
            }
            expect(inputBounds.y + inputBounds.height).toBeLessThanOrEqual(bannerBounds.y);
            expect(buttonBounds.y + buttonBounds.height).toBeLessThanOrEqual(
                bannerBounds.y,
            );
        }
    }
    await page.setViewportSize({width: 390, height: 844});
    await page.evaluate(() => window.scrollTo(0, 0));
    await englishInput.fill("A note from this week");
    await englishButton.click();
    await expect(englishDemo.locator("[data-idea-demo-slot]")).toHaveText(
        "A note from this week",
    );
    await expect(englishDemo.locator("[data-idea-demo-note]")).toHaveText(
        "Added to the sample Thursday.",
    );
    await expect(englishInput).toHaveValue("");
    await expect(page.locator("#readiness")).toContainText("Validating");
    await expect(
        page.getByText("LinkedIn and Threads publishing is under validation.", {exact: true}),
    ).toHaveCount(1);
    const englishWaitlist = page.locator("#waitlist");
    const englishWaitlistForm = englishWaitlist.locator("[data-waitlist-form]").first();
    if (await englishWaitlistForm.count()) {
        await expect(englishWaitlistForm).toBeVisible();
    } else {
        await expect(
            englishWaitlist.getByRole("link", {name: "Join the live waitlist"}),
        ).toHaveAttribute("href", "https://profiletailors.com/#waitlist");
    }

    await page.goto(new URL("/es/", process.env.MARKETING_SMOKE_URL).toString());
    const spanishDemo = page.locator("[data-idea-demo]");
    const spanishInput = spanishDemo.getByRole("textbox", {name: "Prueba una idea"});
    await spanishInput.fill("Una nota para esta semana");
    await spanishInput.press("Enter");
    await expect(spanishDemo.locator("[data-idea-demo-slot]")).toHaveText(
        "Una nota para esta semana",
    );
    await expect(spanishDemo.locator("[data-idea-demo-note]")).toHaveText(
        "Añadida al jueves de muestra.",
    );
    await expect(page.locator("#readiness")).toContainText("En validación");
    await expect(
        page.getByText("La publicación en LinkedIn y Threads sigue en validación.", {exact: true}),
    ).toHaveCount(1);
    const spanishWaitlist = page.locator("#waitlist");
    const spanishWaitlistForm = spanishWaitlist.locator("[data-waitlist-form]").first();
    if (await spanishWaitlistForm.count()) {
        await expect(spanishWaitlistForm).toBeVisible();
    } else {
        await expect(
            spanishWaitlist.getByRole("link", {name: "Abrir la lista de espera"}),
        ).toHaveAttribute("href", "https://profiletailors.com/#waitlist");
    }
    expect(waitlistRequests).toEqual([]);
});

test("marketing hero keeps mobile layout stable while the idea preview initializes", async ({page}) => {
    await page.addInitScript(() => {
        window.__layoutShiftScore = 0;
        new PerformanceObserver((list) => {
            for (const entry of list.getEntries()) {
                if (!entry.hadRecentInput) window.__layoutShiftScore += entry.value;
            }
        }).observe({type: "layout-shift", buffered: true});
    });

    for (const viewport of [
        {width: 390, height: 844},
        {width: 320, height: 720},
    ]) {
        await page.setViewportSize(viewport);
        await page.goto(process.env.MARKETING_SMOKE_URL, {waitUntil: "domcontentloaded"});
        await expect(page.locator("[data-idea-demo-form] input")).toBeVisible();
        await page.evaluate(() => document.fonts.ready);
        await page.evaluate(
            () => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))),
        );

        const cls = await page.evaluate(() => window.__layoutShiftScore);
        expect(cls, `CLS at ${viewport.width}px`).toBeLessThan(0.1);
    }
});

test("marketing waitlist submits a marketing request to the Hub", async ({page}) => {
    await page.goto(process.env.MARKETING_SMOKE_URL);
    const form = page.locator("[data-waitlist-form]").first();
    await expect(form).toBeVisible();
    await form.locator("[data-waitlist-email]").fill("marketing@example.test");
    await form.locator("[data-waitlist-consent-marketing]").check();
    await form.locator("[data-waitlist-submit]").click();
    await expect(form.locator("[data-waitlist-success]")).toBeVisible();
});
