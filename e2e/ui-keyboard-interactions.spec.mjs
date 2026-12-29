import {expect, test} from "@playwright/test";
import {startKeyboardFixture} from "./fixtures/ui-keyboard/server.mjs";

let fixture;
test.beforeAll(async () => {
    fixture = await startKeyboardFixture();
});
test.afterAll(async () => {
    await fixture?.close();
});
test.beforeEach(async ({page}) => {
    const origin = new URL(fixture.url).origin;
    // The actual application stylesheet has a remote font import; no external calls are needed.
    await page.route("**/*", (route) =>
        new URL(route.request().url()).origin === origin ? route.continue() : route.abort(),
    );
    await page.goto(fixture.url);
});

test("carousel arrows move slides but do not steal an editable descendant's arrows", async ({page}) => {
    const carousel = page.getByRole("region", {name: "Example slides"});
    const selected = page.locator("#selected");
    await expect(selected).toHaveText("0");
    await carousel.focus();
    await page.keyboard.press("ArrowRight");
    await expect(selected).toHaveText("1");
    await page.keyboard.press("ArrowLeft");
    await expect(selected).toHaveText("0");
    const field = page.getByRole("textbox", {name: "Slide field"});
    await field.focus();
    await field.evaluate((input) => input.setSelectionRange(2, 2));
    await page.keyboard.press("ArrowRight");
    expect(await field.evaluate((input) => input.selectionStart)).toBe(3);
    await expect(selected).toHaveText("0");
});

for (const name of ["command", "combobox"]) {
    test(`${name} search icon is decorative, with pointer focus and no extra tab stop`, async ({page}) => {
        const section = page.locator(`#${name}-proof`);
        const icon = section.locator("[data-slot=input-group-addon]");
        const input = section.locator("input");
        await expect(input).toBeVisible();
        await expect(icon).toHaveAttribute("aria-hidden", "true");
        await expect(icon).not.toHaveAttribute("tabindex", "0");
        await section.locator(`#before-${name}`).focus();
        await page.keyboard.press("Tab");
        await expect(input).toBeFocused();
        await page.keyboard.press("Tab");
        await expect(section.locator(`#after-${name}`)).toBeFocused();
        await icon.click();
        await expect(input).toBeFocused();
    });
}

test("a default addon still focuses its input by keyboard and preserves nested native buttons", async ({page}) => {
    const root = page.locator("#default-addon");
    const addon = root.locator("[data-slot=input-group-addon]").first();
    const input = root.locator("#addon-field");
    await expect(addon).toHaveAttribute("tabindex", "0");
    await addon.focus();
    await page.keyboard.press("Enter");
    await expect(input).toBeFocused();
    await addon.focus();
    await page.keyboard.press("Space");
    await expect(input).toBeFocused();
    const button = root.getByRole("button", {name: "Action"});
    await button.focus();
    await page.keyboard.press("Enter");
    await expect(root.locator("#clicks")).toHaveText("1");
    await expect(button).toBeFocused();
});
