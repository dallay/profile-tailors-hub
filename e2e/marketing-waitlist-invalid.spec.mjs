import { expect, test } from "@playwright/test";

test("marketing waitlist rejects empty and malformed emails with accessible validation errors", async ({
  page,
}) => {
  const waitlistPosts = [];

  await test.step("Open the marketing site and locate the waitlist form", async () => {
    page.on("request", (request) => {
      if (request.method() === "POST" && request.url().includes("/api/waitlists/")) {
        waitlistPosts.push(request.url());
      }
    });
    await page.goto(process.env.MARKETING_SMOKE_URL);
    await expect(page.locator("[data-waitlist-form]").first()).toBeVisible();
  });

  await test.step("Submit an empty email address and verify an accessible error appears", async () => {
    const form = page.locator("[data-waitlist-form]").first();
    await form.locator("[data-waitlist-submit]").click();
    const errorBanner = form.locator("[data-waitlist-error]");
    await expect(errorBanner).toBeVisible();
    await expect(errorBanner).toHaveAttribute("role", "alert");
    await expect(form.locator("[data-waitlist-success]")).toBeHidden();
  });

  await test.step("Submit a malformed email address and verify no API request is sent", async () => {
    const form = page.locator("[data-waitlist-form]").first();
    await form.locator("[data-waitlist-email]").fill("not-an-email");
    await form.locator("[data-waitlist-submit]").click();
    await expect(form.locator("[data-waitlist-error]")).toBeVisible();
    await expect(form.locator("[data-waitlist-success]")).toBeHidden();
    expect(waitlistPosts).toEqual([]);
  });
});
