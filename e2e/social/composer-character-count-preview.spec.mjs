import { expect, test } from "@playwright/test";
import { enroll } from "../fixtures/pt-hub.mjs";

const base = new URL(process.env.PT_HUB_SMOKE_URL);
test("Social composer counts characters like the server and previews the post", async ({ page }) => {
  test.setTimeout(120_000);
  // Step 1: Enroll a user and resolve their workspace publishing URL.
  await enroll(page, { name: "Social Composer User", email: "social-composer@example.test" });
  const socialHref = await page
    .getByRole("navigation", { name: "Products" })
    .getByRole("link", { name: "Social", exact: true })
    .getAttribute("href");
  const workspace = /\/w\/([0-9a-f-]{36})\/publishing/.exec(socialHref ?? "")?.[1];
  expect(workspace).toBeDefined();

  // Step 2: Exercise emoji character counting, over-limit blocking, and preview layout across desktop/mobile variants.
  for (const variant of [
    { name: "desktop-light-en", width: 1280, height: 900, theme: "light", language: "en" },
    { name: "desktop-dark-es", width: 1280, height: 900, theme: "dark", language: "es" },
    { name: "mobile-dark-en", width: 390, height: 844, theme: "dark", language: "en" },
    { name: "mobile-light-es", width: 390, height: 844, theme: "light", language: "es" },
  ]) {
    const english = variant.language === "en";
    await page.context().addCookies(
      ["language", "theme"].map((key) => ({ name: `pt_${key}`, value: variant[key], url: base.origin })),
    );
    await page.setViewportSize({ width: variant.width, height: variant.height });
    await page.goto(`/w/${workspace}/publishing?view=drafts&network=threads`);
    await page.getByRole("button", { name: english ? "New post" : "Nueva publicación" }).first().click();
    const composer = page.getByRole("dialog");
    const text = composer.getByLabel(english ? "Post text" : "Texto");
    const save = composer.getByRole("button", { name: english ? "Save draft" : "Guardar borrador" });

    // 500 emoji are 1000 UTF-16 units but 500 characters for the server, so the draft is allowed.
    await text.fill("😀".repeat(500));
    await expect(composer.locator("#post-text-count")).toHaveText(/^500 \/ 500\s*$/);
    await expect(text).not.toHaveAttribute("aria-invalid", "true");
    await expect(save).toBeEnabled();

    await text.fill("😀".repeat(502));
    await expect(composer.locator("#post-text-count")).toContainText(
      english ? "2 characters over the Threads limit" : "2 caracteres por encima del límite de Threads",
    );
    await expect(text).toHaveAttribute("aria-invalid", "true");
    // Over-limit text still warns and marks the field invalid, while Save draft stays enabled for work-in-progress drafts.
    await expect(save).toBeEnabled();

    const draft = english ? "A short post for the preview" : "Una publicación corta para la vista previa";
    await text.fill(draft);
    await expect(save).toBeEnabled();
    const preview = composer.getByRole("region", { name: english ? "Preview on Threads" : "Vista previa en Threads" });
    const mobile = variant.width < 1024;
    if (mobile) {
      await expect(preview).toBeHidden();
      const previewPanel = composer.getByRole("button", { name: english ? "Preview" : "Vista previa", exact: true });
      await previewPanel.click();
      await expect(previewPanel).toHaveAttribute("aria-pressed", "true");
      await expect(
        composer.getByRole("button", { name: english ? "Edit" : "Editar", exact: true }),
      ).toHaveAttribute("aria-pressed", "false");
      await expect(text).toBeHidden();
    }
    await expect(preview).toBeVisible();
    await expect(preview).toContainText(draft);
    await expect(save).toBeVisible();
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    const box = await composer.boundingBox();
    expect(box && box.x >= 0 && box.x + box.width <= variant.width).toBe(true);
    if (process.env.SAAS_SCREENSHOT_DIR) {
      await page.mouse.move(0, 0);
      await page.screenshot({
        path: `${process.env.SAAS_SCREENSHOT_DIR}/social-composer-${variant.name}.png`,
        animations: "disabled",
      });
    }
    await page.keyboard.press("Escape");
    await expect(composer).toHaveCount(0);
  }
});
