import { expect, test } from "@playwright/test";

test("unknown Hub route returns HTTP 404 and renders Error.vue with recovery actions", async ({
  page,
}) => {
  await test.step("Navigate to a non-existent Hub application route", async () => {
    const response = await page.goto("/this-hub-route-does-not-exist-404");
    expect(response?.status()).toBe(404);
  });

  await test.step("Verify Error.vue displays the 404 status and a recovery action", async () => {
    const main = page.locator('main[aria-labelledby="error-heading"]');
    await expect(main).toBeVisible();
    await expect(main).toContainText("404");
    await expect(main.locator("a, button").first()).toBeVisible();
  });
});
