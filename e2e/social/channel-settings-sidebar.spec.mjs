import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { enroll } from "../fixtures/pt-hub.mjs";
test("Social channel settings list connected accounts, and the sidebar connects and opens them", async ({ page }) => {
  test.setTimeout(120_000);
  // Step 1: Enroll a user and open Channel settings in its disconnected empty state.
  await page.setViewportSize({ width: 1280, height: 900 });
  await enroll(page, { name: "Social Channels User", email: "social-channels@example.test" });
  const socialHref = await page
    .getByRole("navigation", { name: "Products" })
    .getByRole("link", { name: "Social", exact: true })
    .getAttribute("href");
  const workspace = /\/w\/([0-9a-f-]{36})\/publishing/.exec(socialHref ?? "")?.[1];
  expect(workspace).toBeDefined();
  await page.goto(`/w/${workspace}/publishing?view=channels&network=linkedin`);

  const settings = page.locator('[aria-labelledby="channel-settings-title"]');
  const sidebar = page.getByRole("navigation", { name: "Product navigation" });
  await expect(settings).toContainText("No channels connected");
  await expect(settings.getByRole("button", { name: "Connect LinkedIn", exact: true })).toBeVisible();
  await expect(sidebar.getByRole("link", { name: "Channel settings", exact: true })).toHaveAttribute(
    "href",
    `/w/${workspace}/publishing?view=channels`,
  );

  // Step 2: Connect LinkedIn from the sidebar and verify channel settings, sidebar link, and a11y.
  // The sidebar connects straight away; the page then lists the profile and the sidebar shows it.
  await sidebar.getByRole("button", { name: "Connect LinkedIn", exact: true }).click();
  await expect(settings).toContainText("1 channel connected");
  await expect(settings).toContainText("LinkedIn profile");
  await expect(sidebar.getByRole("link", { name: /\(LinkedIn\)$/ })).toBeVisible();
  await expect(sidebar.getByRole("button", { name: "Connect LinkedIn", exact: true })).toHaveCount(0);
  expect((await new AxeBuilder({ page }).include('[aria-labelledby="channel-settings-title"]').analyze()).violations).toEqual([]);

  // Step 3: Disconnect LinkedIn from Channel settings and confirm the empty state returns.
  await settings.getByRole("button", { name: /^More actions for / }).click();
  await page.getByRole("menuitem", { name: "Disconnect", exact: true }).click();
  const disconnectConfirm = page.getByRole("alertdialog");
  await expect(disconnectConfirm).toContainText("Disconnect LinkedIn?");
  await disconnectConfirm.getByRole("button", { name: "Disconnect", exact: true }).click();
  await expect(disconnectConfirm).toHaveCount(0);
  await expect(settings).toContainText("No channels connected");
});
