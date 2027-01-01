import { expect, test } from "@playwright/test";
import { enroll, setupSmokePage, sql } from "./fixtures/pt-hub.mjs";

test("Platform admin: deny non-admin access, switch tabs, invite and delete waitlist entries with audit records", async ({
  page,
}) => {
  test.setTimeout(120_000);
  await setupSmokePage(page);
  await enroll(page, { name: "Platform Admin", email: "platform-admin@example.test" });

  // Step 1: Non-admin accounts are denied access to /platform.
  const deniedResponse = await page.request.get("/platform", { maxRedirects: 0 });
  expect(deniedResponse.status()).toBe(403);
  await page.goto("/platform");
  await expect(page.getByText("You don’t have permission to access this page.", { exact: true })).toBeVisible();

  // Step 2: Promote the user to platform administrator and seed a waitlist entry via SQL.
  sql(
    "INSERT INTO platform_administrators (user_id) SELECT id FROM users WHERE email = 'platform-admin@example.test' ON CONFLICT DO NOTHING;",
  );
  sql(
    "INSERT INTO waitlist_entries (email, locale, marketing_requested, requested_at, request_version, status) " +
      "VALUES ('waitlist-review@example.test', 'en', true, EXTRACT(EPOCH FROM NOW())::bigint, '1', 'waiting') " +
      "ON CONFLICT (email) DO UPDATE SET status = 'waiting';",
  );

  // Step 3: Load /platform as an administrator and verify the seeded waitlist entry.
  await page.goto("/platform");
  await expect(page.getByRole("heading", { name: "Platform administration", exact: true })).toBeVisible();
  const entryRow = page
    .locator("main div")
    .filter({ has: page.getByText("waitlist-review@example.test", { exact: true }) })
    .filter({ has: page.getByRole("button", { name: "Delete", exact: true }) })
    .last();
  await expect(entryRow).toBeVisible();
  await expect(entryRow).toContainText("Waiting");

  // Step 4: Mark the waitlist entry as invited via POST /platform/waitlist/{id}.
  await entryRow.getByRole("button", { name: "Mark invited", exact: true }).click();
  await expect(entryRow).toContainText("Invited");
  await expect(entryRow.getByRole("button", { name: "Mark waiting", exact: true })).toBeVisible();

  // Step 5: Switch across Accounts, Audit, Newsletter delivery, and back to Waitlist.
  await page.getByRole("button", { name: "Accounts", exact: true }).click();
  await expect(page.getByText(/platform-admin@example\.test.*platform administrator/)).toBeVisible();

  await page.getByRole("button", { name: "Audit", exact: true }).click();
  await expect(page.getByText(/waitlist\.invited/).first()).toBeVisible();

  await page.getByRole("button", { name: "Newsletter delivery", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Newsletter delivery", exact: true })).toBeVisible();
  await expect(page.getByText("Pending", { exact: true })).toBeVisible();

  await page.getByRole("button", { name: "Waitlist", exact: true }).click();
  await expect(entryRow).toBeVisible();

  // Step 6: Delete the waitlist entry through its confirmation dialog and verify audit recording.
  await entryRow.getByRole("button", { name: "Delete", exact: true }).click();
  const confirmDialog = page.getByRole("alertdialog");
  await expect(confirmDialog).toContainText("Delete waitlist entry for waitlist-review@example.test?");
  await confirmDialog.getByRole("button", { name: "Delete entry", exact: true }).click();
  await expect(confirmDialog).toBeHidden();
  await expect(page.getByText("waitlist-review@example.test", { exact: true })).toHaveCount(0);

  await page.getByRole("button", { name: "Audit", exact: true }).click();
  await expect(page.getByText(/waitlist\.delete/).first()).toBeVisible();
});
