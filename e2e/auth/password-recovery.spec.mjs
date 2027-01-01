import { expect, test } from "@playwright/test";
import { enroll, logOffsets, logSince, password, signOut } from "../fixtures/pt-hub.mjs";

const base = new URL(process.env.PT_HUB_SMOKE_URL);
test("password recovery changes the credential and refuses a second use of the reset link", async ({
  page,
}) => {
  // Step 1: Enroll a new user and sign out to start from the login screen.
  const email = "recovery@example.test";
  const newPassword = "second-smoke-password";
  await enroll(page, { name: "Recovery User", email });
  await signOut(page);
  await expect(page).toHaveURL(/\/login$/);

  // Step 2: Request a password reset link and read it from the local mailer log.
  const logStart = logOffsets();
  await page.getByRole("link", { name: "Forgot your password?" }).click();
  await expect(page.getByRole("heading", { name: "Reset your password" })).toBeVisible();
  await page.getByLabel("Email", { exact: true }).fill(email);
  await page.getByRole("button", { name: "Send reset link" }).click();
  await expect(page.getByText("If that email has an account", { exact: false })).toBeVisible();

  let resetLink;
  await expect
    .poll(
      () => {
        const log = logSince(logStart);
        const candidates =
          log.match(/http:\/\/127\.0\.0\.1:\d+\/reset-password\/[\w-]+\?email=[\w.%@+-]+/g) ?? [];
        resetLink = candidates.find((candidate) => {
          const url = new URL(candidate);
          return url.origin === base.origin && url.searchParams.get("email") === email;
        });
        return Boolean(resetLink);
      },
      { message: "Reset link appears in the local test mailer" },
    )
    .toBe(true);

  // Step 3: Reset the password with the link, then verify replaying the link is rejected.
  const submitPassword = async (value) => {
    await page.getByLabel("New password", { exact: true }).fill(value);
    await page.getByLabel("Confirm new password", { exact: true }).fill(value);
    await page.getByRole("button", { name: "Save new password" }).click();
  };
  await page.goto(resetLink);
  await submitPassword(newPassword);
  await expect(page).toHaveURL(/\/login$/);

  await page.goto(resetLink);
  await submitPassword("unauthorized-replay-password");
  await expect(page.getByRole("alert")).toContainText(/invalid|expired/i);

  // Step 4: Confirm the old password fails and the new password signs into the overview.
  await page.goto("/login");
  await page.getByLabel("Email", { exact: true }).fill(email);
  await page.getByLabel("Password", { exact: true }).fill(password);
  await page.getByRole("button", { name: "Sign in", exact: true }).click();
  await expect(page.getByRole("alert")).toContainText(/credentials/i);
  await expect(page.getByLabel("Email", { exact: true })).toHaveValue(email);
  await expect(page.getByLabel("Password", { exact: true })).toHaveValue("");
  await page.getByLabel("Password", { exact: true }).fill(newPassword);
  await page.getByRole("button", { name: "Sign in", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Overview", exact: true })).toBeVisible();
  await expect(page.locator('[data-workspace-tour="workspace"]')).toContainText(
    "Personal workspace",
  );
});
