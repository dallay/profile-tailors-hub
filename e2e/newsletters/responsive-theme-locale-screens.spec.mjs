import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { enroll } from "../fixtures/pt-hub.mjs";
import { captureVariant, showVariant } from "../fixtures/social.mjs";
test("Newsletters screens render their own content on desktop and mobile in both themes and languages", async ({
  page,
}) => {
  test.setTimeout(180_000);
  // Step 1: Enroll a user and seed one draft and one subscriber in Newsletters.
  await enroll(page, { name: "Newsletter Screens User", email: "newsletter-screens@example.test" });
  const newslettersHref = await page
    .getByRole("navigation", { name: "Products" })
    .getByRole("link", { name: "Newsletters", exact: true })
    .getAttribute("href");
  const workspace = /\/w\/([0-9a-f-]{36})\/newsletters/.exec(newslettersHref ?? "")?.[1];
  expect(workspace).toBeDefined();

  await page.goto(`/w/${workspace}/newsletters?tab=drafts`);
  await page.getByLabel("Subject", { exact: true }).fill("Synthetic welcome issue");
  await page.getByLabel("Content", { exact: true }).fill("Synthetic fixture content for screenshots.");
  await page.getByRole("button", { name: "Save draft", exact: true }).click();
  await expect(page.getByRole("button", { name: /Synthetic welcome issue/ })).toBeVisible();
  await page.goto(`/w/${workspace}/newsletters?tab=subscribers`);
  await page.getByLabel("Email", { exact: true }).fill("reader@example.test");
  await page.getByLabel("Consent evidence", { exact: true }).fill("Synthetic fixture consent");
  await page.getByLabel("I have permission to send this person newsletters.").check();
  await page.getByRole("button", { name: "Add subscriber", exact: true }).click();
  await expect(page.getByText("reader@example.test", { exact: true })).toBeVisible();

  // Step 2: Verify each Newsletters screen renders its localized heading across desktop/mobile and theme variants.
  const screens = [
    { tab: "overview", heading: ["Overview", "Resumen"] },
    { tab: "drafts", heading: ["Drafts", "Borradores"] },
    { tab: "subscribers", heading: ["Subscribers", "Suscriptores"] },
    { tab: "sending", heading: ["Sending", "Envío"] },
    { tab: "workflows", heading: ["Workflows", "Flujos de trabajo"] },
  ];
  const variants = [
    { name: "desktop-light-en", width: 1280, height: 900, theme: "light", language: "en" },
    { name: "mobile-dark-es", width: 390, height: 844, theme: "dark", language: "es" },
  ];
  for (const variant of variants) {
    const english = await showVariant(page, variant, `/w/${workspace}/newsletters`);
    await expect(page.locator("html")).toHaveAttribute("data-theme-mode", variant.theme);
    for (const screen of screens) {
      await page.goto(`/w/${workspace}/newsletters?tab=${screen.tab}`);
      await expect(
        page.getByRole("heading", { level: 1, name: screen.heading[english ? 0 : 1], exact: true }),
      ).toBeVisible();
      await captureVariant(page, `newsletters-${screen.tab}-${variant.name}`);
    }
  }

  // Step 3: Verify overview checklist progress, template navigation, and accessibility audit.
  await showVariant(page, variants[0], `/w/${workspace}/newsletters`);
  await expect(page.getByRole("heading", { name: "Set up this publication", exact: true })).toBeVisible();
  // The overview reads only recorded data: one subscriber, no deliveries, so no delivery percentage.
  await expect(page.getByText("100% of 1 recorded", { exact: true })).toBeVisible();
  await expect(page.getByText("No deliveries recorded yet.", { exact: true })).toBeVisible();
  const setup = page.getByRole("listitem").filter({ hasText: "Add your first subscribers" });
  await expect(setup.getByText("Done", { exact: true })).toBeVisible();
  await page
    .getByRole("listitem")
    .filter({ hasText: "Save a template" })
    .getByRole("link", { name: "Open: Save a template" })
    .click();
  await expect(page).toHaveURL(/tab=templates/);
  await expect(page.getByRole("heading", { level: 1, name: "Templates", exact: true })).toBeVisible();

  await page.goto(`/w/${workspace}/newsletters`);
  const overviewA11y = await new AxeBuilder({ page }).analyze();
  expect(overviewA11y.violations).toEqual([]);
});
