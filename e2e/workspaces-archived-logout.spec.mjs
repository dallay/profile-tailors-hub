import { expect, test } from "@playwright/test";
import { enroll, makeWorkspace, setupSmokePage } from "./fixtures/pt-hub.mjs";

test("Workspaces archived and logout: archive, restore a workspace, sign out, and block unauthenticated access", async ({
  page,
}) => {
  test.setTimeout(120_000);
  await setupSmokePage(page);
  await enroll(page, { name: "Archive owner", email: "archive-logout@example.test" });

  // Step 1: Create a team workspace that can be archived by leaving as the sole member.
  const workspacePath = await makeWorkspace(page, "Archive Me");
  await expect(page).toHaveURL(new RegExp(`${workspacePath}$`));

  // Step 2: Archive the workspace from Settings -> Danger zone -> Leave workspace.
  await page.getByRole("tab", { name: "Danger zone", exact: true }).click();
  await page.getByRole("button", { name: "Leave workspace", exact: true }).click();
  const confirmDialog = page.getByRole("alertdialog");
  await expect(confirmDialog).toContainText("Leave workspace?");
  await confirmDialog.getByRole("button", { name: "Confirm", exact: true }).click();
  await expect(confirmDialog).toBeHidden();
  await expect(page).toHaveURL(/\/workspaces$/);

  // Step 3: Visit /workspaces/archived, verify the archived workspace is listed, and restore it.
  await page.goto("/workspaces/archived");
  await expect(page.getByRole("heading", { name: "Archived workspaces", exact: true })).toBeVisible();
  const archivedRow = page.getByRole("row").filter({ hasText: "Archive Me" });
  await expect(archivedRow).toBeVisible();
  const [restoreResponse] = await Promise.all([
    page.waitForResponse(
      (response) =>
        response.url().endsWith(`${workspacePath}/actions`) && response.request().method() === "POST",
    ),
    archivedRow.getByRole("button", { name: "Restore", exact: true }).click(),
  ]);
  expect(restoreResponse.ok()).toBe(true);
  await expect(page).toHaveURL(new RegExp(`${workspacePath}$`));
  await expect(page.getByRole("heading", { name: "Archive Me", exact: true })).toBeVisible();

  // Step 4: Confirm the workspace is active again on /workspaces and no longer listed as archived.
  await page.goto("/workspaces");
  await expect(page.getByRole("row").filter({ hasText: "Archive Me" })).toBeVisible();
  await page.goto("/workspaces/archived");
  await expect(page.getByText("No recoverable workspaces", { exact: true })).toBeVisible();

  // Step 5: Sign out via the sidebar account menu (POST /logout) and confirm session invalidation.
  await page.getByRole("button", { name: /Open account menu/ }).click();
  await page.getByRole("menuitem", { name: "Sign out", exact: true }).click();
  await expect(page).toHaveURL(/\/login$/);

  const unauthenticated = await page.request.get("/workspaces", { maxRedirects: 0 });
  expect(unauthenticated.status()).toBe(302);
  expect(unauthenticated.headers().location).toContain("/login");

  await page.goto("/workspaces");
  await expect(page).toHaveURL(/\/login$/);
});
