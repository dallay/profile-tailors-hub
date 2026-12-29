import AxeBuilder from "@axe-core/playwright";
import { expect } from "@playwright/test";

export async function verifyWorkspaceTour(page) {
  const dialog = page.getByRole("dialog");
  const launcher = page.getByRole("button", { name: "Guided tour" });

  await expect(launcher).toBeVisible();
  await expect(dialog).toHaveCount(0);
  await launcher.click();

  await expect(dialog.getByRole("heading", { name: "Your workspace" })).toBeVisible();
  await expect(dialog).toContainText("1 of 3");
  if (process.env.SAAS_SCREENSHOT_DIR) {
    await page.screenshot({
      path: process.env.SAAS_SCREENSHOT_DIR + "/after-desktop.png",
      animations: "disabled",
    });
  }
  await dialog.getByRole("button", { name: "Next", exact: true }).click();
  await expect(dialog.getByRole("heading", { name: "Plan a publication" })).toBeVisible();
  await dialog.getByRole("button", { name: "Previous", exact: true }).click();
  await expect(dialog.getByRole("heading", { name: "Your workspace" })).toBeVisible();
  await dialog.getByRole("button", { name: "Next", exact: true }).click();
  await dialog.getByRole("button", { name: "Next", exact: true }).click();
  await expect(dialog.getByRole("heading", { name: "Manage your workspace" })).toBeVisible();
  await dialog.getByRole("button", { name: "Finish tour" }).click();
  await expect(dialog).toHaveCount(0);
  await expect(launcher).toBeFocused();
  await expect(page).toHaveURL(/\/$/);

  await page.reload();
  await expect(launcher).toBeVisible();
  await expect(dialog).toHaveCount(0);
  await launcher.click();
  await expect(dialog.getByRole("heading", { name: "Your workspace" })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);
  await expect(launcher).toBeFocused();

  await page.getByRole("button", { name: "Language: EN" }).click();
  await page.getByRole("menuitemradio", { name: /Español/ }).click();
  await page.getByRole("button", { name: "Visita guiada" }).click();
  await expect(dialog.getByRole("heading", { name: "Tu espacio de trabajo" })).toBeVisible();
  await expect(dialog).toContainText("1 de 3");
  await dialog.getByRole("button", { name: "Cerrar visita" }).click();
  await expect(dialog).toHaveCount(0);

  await page.getByRole("button", { name: "Idioma: ES" }).click();
  await page.getByRole("menuitemradio", { name: /English/ }).click();
  const viewport = page.viewportSize();
  await page.setViewportSize({ width: 360, height: 740 });
  await page.emulateMedia({ colorScheme: "dark", reducedMotion: "reduce" });
  await launcher.click();
  await expect(dialog.getByRole("heading", { name: "Your workspace" })).toBeVisible();
  const bounds = await dialog.boundingBox();
  expect(bounds.x).toBeGreaterThanOrEqual(0);
  expect(bounds.x + bounds.width).toBeLessThanOrEqual(360);
  const accessibility = await new AxeBuilder({ page })
    .include(".workspace-tour-popover")
    .withRules(["aria-dialog-name", "color-contrast"])
    .analyze();
  expect(accessibility.violations).toEqual([]);
  if (process.env.SAAS_SCREENSHOT_DIR) {
    await page.screenshot({
      path: process.env.SAAS_SCREENSHOT_DIR + "/after-mobile.png",
      animations: "disabled",
    });
  }
  await dialog.getByRole("button", { name: "Close tour" }).click();
  await expect(dialog).toHaveCount(0);

  await page.setViewportSize(viewport);
  await page.emulateMedia({ colorScheme: "light", reducedMotion: "no-preference" });
}
