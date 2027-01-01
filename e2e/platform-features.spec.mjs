import { expect, test } from "@playwright/test";
import { enroll, makeWorkspace, setupSmokePage, sql } from "./fixtures/pt-hub.mjs";

test.afterEach(() => {
  // The switches reach every workspace, so a failure here must not hide Social from other journeys.
  sql("DELETE FROM feature_switches");
});

test("Feature switches: turn Social off for everyone, then back on for one workspace", async ({ page }, testInfo) => {
  test.setTimeout(120_000);
  await setupSmokePage(page);
  await enroll(page, { name: "Switch Admin", email: "switch-admin@example.test" });
  sql(
    "INSERT INTO platform_administrators (user_id) SELECT id FROM users WHERE email = 'switch-admin@example.test' ON CONFLICT DO NOTHING;",
  );
  const beta = (await makeWorkspace(page, "Switch Beta")).match(/[0-9a-f-]{36}/)[0];
  const other = (await makeWorkspace(page, "Switch Other")).match(/[0-9a-f-]{36}/)[0];
  const social = page.getByRole("link", { name: "Social", exact: true });
  const openTab = async () => {
    await page.goto("/platform");
    await page.getByRole("button", { name: "Features", exact: true }).click();
  };

  // Step 1: Cancelling the confirmation leaves Social on.
  await openTab();
  const everyone = page.getByRole("switch", { name: "Social", exact: true });
  await expect(everyone).toBeChecked();
  await everyone.click();
  const dialog = page.getByRole("alertdialog");
  await expect(dialog).toContainText("Turn off Social for everyone?");
  await dialog.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(dialog).toBeHidden();
  await expect(everyone).toBeChecked();

  // Step 2: Confirming it removes Social from the menu and its pages.
  await everyone.click();
  await dialog.getByRole("button", { name: "Turn off", exact: true }).click();
  await expect(dialog).toBeHidden();
  await expect(everyone).not.toBeChecked();
  await expect(social).toHaveCount(0);
  for (const workspace of [beta, other]) {
    expect((await page.request.get(`/w/${workspace}/publishing`)).status()).toBe(404);
  }

  // Step 3: A workspace found by name gets Social back, and is listed as an exception.
  await page.getByLabel("Workspace name or ID").fill("switch beta");
  await page.getByRole("button", { name: "Search", exact: true }).click();
  const found = page.getByRole("list", { name: "Workspace name or ID" });
  await expect(found.getByRole("listitem")).toHaveCount(1);
  await expect(found.getByLabel("Social", { exact: true })).toHaveValue("inherit");
  await found.getByLabel("Social", { exact: true }).selectOption("enabled");
  const exceptions = page.getByRole("list", { name: "Workspaces with exceptions" });
  await expect(exceptions.getByText("Switch Beta", { exact: true })).toBeVisible();
  await expect(found.getByLabel("Social", { exact: true })).toHaveValue("enabled");
  await page.screenshot({ path: testInfo.outputPath("features.png"), fullPage: true });

  // Step 4: Only that workspace has Social, in its menu and by address.
  await page.goto(`/w/${beta}/publishing`);
  await expect(social.first()).toBeVisible();
  expect((await page.request.get(`/w/${other}/publishing`)).status()).toBe(404);
  await page.goto(`/w/${other}/ideas`);
  await expect(page.getByRole("link", { name: "Ideas", exact: true }).first()).toBeVisible();
  await expect(social).toHaveCount(0);

  // Step 5: Both changes are on record.
  await page.goto("/platform");
  await page.getByRole("button", { name: "Audit", exact: true }).click();
  await expect(page.getByText(/feature\.social\.disabled/).first()).toBeVisible();
  await expect(page.getByText(/feature\.social\.enabled/).first()).toBeVisible();
});
