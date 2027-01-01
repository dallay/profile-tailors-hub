import { expect, test } from "@playwright/test";

test("empty login form is blocked by required validation and stays on /login", async ({
  page,
}) => {
  const loginPosts = [];

  await test.step("Open /login and listen for POST /login submissions", async () => {
    page.on("request", (request) => {
      if (request.method() === "POST" && new URL(request.url()).pathname === "/login") {
        loginPosts.push(request.url());
      }
    });
    await page.goto("/login");
    await expect(page.locator("#email")).toBeVisible();
    await expect(page.locator("#password")).toBeVisible();
  });

  await test.step("Submit the login form without entering credentials", async () => {
    await page.locator('button[type="submit"]').click();
  });

  await test.step("Verify native constraint validation prevents submission", async () => {
    const emailMissing = await page
      .locator("#email")
      .evaluate((input) => input.validity.valueMissing);
    const passwordMissing = await page
      .locator("#password")
      .evaluate((input) => input.validity.valueMissing);
    expect(emailMissing).toBe(true);
    expect(passwordMissing).toBe(true);
    expect(loginPosts).toEqual([]);
    await expect(page).toHaveURL(/\/login$/);
  });
});
