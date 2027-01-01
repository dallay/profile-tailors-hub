import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { newsletterWorkspace } from "../fixtures/newsletters.mjs";
import { captureVariant, showVariant, socialVariants } from "../fixtures/social.mjs";
test("Newsletters open one issue's detail page from its list, the dashboard and a direct link", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  const workspace = await newsletterWorkspace(page, {
    name: "Newsletter Detail User",
    email: "newsletter-detail@example.test",
  });
  await page.goto(`/w/${workspace}/newsletters?tab=drafts`);
  await page.getByLabel("Subject", { exact: true }).fill("Synthetic detail draft");
  await page.getByLabel("Content", { exact: true }).fill("First synthetic line.\nSecond synthetic line.");
  await page.getByRole("button", { name: "Save draft", exact: true }).click();
  await expect(page.getByRole("button", { name: /Synthetic detail draft/ })).toHaveCount(1);

  await page.getByRole("link", { name: "Details: Synthetic detail draft", exact: true }).click();
  await expect(page).toHaveURL(new RegExp(`/w/${workspace}/newsletters/campaigns/[0-9a-f-]{36}$`));
  const detailUrl = page.url();
  await expect(page.getByRole("heading", { level: 1, name: "Synthetic detail draft" })).toBeVisible();
  await expect(page.getByText("First synthetic line.\nSecond synthetic line.")).toBeVisible();
  await expect(page.getByText("Draft", { exact: true })).toBeVisible();
  await expect(page.getByText(/^Not sent\./)).toBeVisible();
  const audit = await new AxeBuilder({ page }).analyze();
  expect(audit.violations).toEqual([]);
  await captureVariant(page, "newsletters-issue-detail-desktop-light-en");

  // The breadcrumb returns to the list the issue belongs to.
  await page.getByRole("navigation", { name: "breadcrumb" }).getByRole("link", { name: "Drafts", exact: true }).click();
  await expect(page).toHaveURL(/tab=drafts/);
  await expect(page.getByRole("button", { name: /Synthetic detail draft/ })).toHaveCount(1);

  // Details waits while a save is in flight, so the save's result is never dropped.
  await page.getByLabel("Subject", { exact: true }).fill("Synthetic second draft");
  await page.getByLabel("Content", { exact: true }).fill("Saved while Details is clicked.");
  let releaseSave;
  const saveHeld = new Promise((resolve) => (releaseSave = resolve));
  await page.route(/\/newsletters\/campaigns(\?|$)/, async (route) => {
    if (route.request().method() === "POST") await saveHeld;
    await route.continue();
  });
  await page.getByRole("button", { name: "Save draft", exact: true }).click();
  const details = page.getByRole("link", { name: "Details: Synthetic detail draft", exact: true });
  await expect(details).toHaveAttribute("aria-disabled", "true");
  // A mouse user can still click it; the click must not start a visit.
  const box = await details.boundingBox();
  expect(box).not.toBeNull();
  await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2);
  releaseSave();
  await expect(page.getByText("Draft saved.")).toBeVisible();
  await expect(page).toHaveURL(/tab=drafts/);
  await expect(page.getByRole("button", { name: /Synthetic second draft/ })).toHaveCount(1);
  await page.unroute(/\/newsletters\/campaigns(\?|$)/);

  // The workspace dashboard links each newsletter draft to the same record.
  await page.goto("/");
  await page.getByRole("link", { name: /Synthetic detail draft/ }).click();
  await expect(page).toHaveURL(detailUrl);

  for (const variant of [socialVariants[1], socialVariants[2]]) {
    const english = await showVariant(page, variant, new URL(detailUrl).pathname);
    await expect(page.getByRole("heading", { level: 1, name: "Synthetic detail draft" })).toBeVisible();
    await expect(page.getByText(english ? "Draft" : "Borrador", { exact: true })).toBeVisible();
    await captureVariant(page, `newsletters-issue-detail-${variant.name}`);
  }
});
