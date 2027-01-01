import { expect, test } from "@playwright/test";

test("invalid or expired workspace invitation token is rejected on registration", async ({
  page,
}) => {
  const invalidToken = "0".repeat(64);

  await test.step("Open /register with an unknown or expired invitation token fragment", async () => {
    await page.goto(`/register#invite=${invalidToken}`);
    await expect(page.getByLabel("Name", { exact: true })).toBeVisible();
    await expect(page.locator('input[name="invite_token"]')).toHaveValue(invalidToken);
  });

  await test.step("Submit the registration form using the invalid invitation link", async () => {
    await page.getByLabel("Name", { exact: true }).fill("Invalid Invite User");
    await page.getByLabel("Email", { exact: true }).fill("invalid-invite@example.test");
    await page.getByLabel("Password", { exact: true }).fill("synthetic-invalid-invite-123");
    await page
      .getByLabel("Confirm password", { exact: true })
      .fill("synthetic-invalid-invite-123");
    await page.getByRole("button", { name: "Create an account", exact: true }).click();
  });

  await test.step("Verify the invalid invitation is rejected and does not reach /verify-email", async () => {
    await expect(page.getByRole("alert")).toBeVisible();
    await expect(page).toHaveURL(/\/register/);
  });
});
