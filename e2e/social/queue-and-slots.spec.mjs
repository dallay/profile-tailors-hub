import { expect, test } from "@playwright/test";
import { enroll } from "../fixtures/pt-hub.mjs";
import { chooseScheduleMode, schedulePicker } from "../fixtures/social.mjs";

const base = new URL(process.env.PT_HUB_SMOKE_URL);
test("Social queue lists queued posts and open posting slots by day", async ({ page }) => {
  test.setTimeout(180_000);
  // Step 1: Enroll a user, configure daily posting slots, connect LinkedIn, and queue a post.
  await enroll(page, { name: "Social Queue User", email: "social-queue@example.test" });
  const socialHref = await page
    .getByRole("navigation", { name: "Products" })
    .getByRole("link", { name: "Social", exact: true })
    .getAttribute("href");
  const workspace = /\/w\/([0-9a-f-]{36})\/publishing/.exec(socialHref ?? "")?.[1];
  expect(workspace).toBeDefined();
  const csrf = (await page.context().cookies(base.origin)).find((cookie) => cookie.name === "XSRF-TOKEN");
  const headers = { Accept: "application/json", "X-XSRF-TOKEN": decodeURIComponent(csrf?.value ?? "") };
  const endpoint = (path) => new URL(`/w/${workspace}/publishing/${path}?network=linkedin`, base).toString();

  const form = { time_zone: "UTC", enabled: "true" };
  for (let weekday = 1; weekday <= 7; weekday += 1) {
    form[`slots[${weekday - 1}][weekday]`] = String(weekday);
    form[`slots[${weekday - 1}][local_time]`] = "08:00";
  }
  const schedule = await page.request.post(endpoint("schedule"), { form, headers, maxRedirects: 0 });
  expect(schedule.status()).toBeLessThan(400);
  expect((await page.request.post(endpoint("connect"), { data: {}, headers })).ok()).toBe(true);
  const queued = await page.request.post(endpoint("posts"), {
    data: {
      request_key: "social-queue-post",
      action: "queue",
      body: "Queued for the next posting slot",
      driver: "simulated",
      expected_delivery_target: "simulated",
    },
    headers,
  });
  expect(queued.ok()).toBe(true);

  // Step 2: Verify the queue list, open slots, layout, and slot-prefilled composer across theme/locale variants.
  const variants = [
    { name: "desktop-light-en", width: 1280, height: 900, theme: "light", language: "en" },
    { name: "desktop-dark-es", width: 1280, height: 900, theme: "dark", language: "es" },
    { name: "mobile-dark-en", width: 390, height: 844, theme: "dark", language: "en" },
    { name: "mobile-light-es", width: 390, height: 844, theme: "light", language: "es" },
  ];
  for (const variant of variants) {
    const english = variant.language === "en";
    await page.context().addCookies(
      ["language", "theme"].map((key) => ({ name: `pt_${key}`, value: variant[key], url: base.origin })),
    );
    await page.setViewportSize({ width: variant.width, height: variant.height });
    await page.goto(`/w/${workspace}/publishing?view=queue&network=linkedin`);
    await expect(page.locator("html")).toHaveAttribute("data-theme-mode", variant.theme);

    const queue = page.getByRole("region", { name: english ? "Queue by day" : "Cola por día" });
    await expect(queue.getByRole("button", { name: /Queued for the next posting slot/ })).toBeVisible();
    const openSlots = queue.getByRole("button", {
      name: english ? /^New post for / : /^Nueva publicación para /,
    });
    expect(await openSlots.count()).toBeGreaterThan(5);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    if (process.env.SAAS_SCREENSHOT_DIR) {
      await page.screenshot({
        path: `${process.env.SAAS_SCREENSHOT_DIR}/social-queue-${variant.name}.png`,
        fullPage: true,
      });
    }

    await openSlots.first().click();
    const composer = page.getByRole("dialog");
    await expect(composer).toBeVisible();
    await expect(schedulePicker(composer, english)).toHaveAttribute(
      "data-value",
      /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}$/,
    );
    await chooseScheduleMode(page, "next", english);
    await expect(composer.getByText(english ? /^Next free slot: / : /^Próximo hueco libre: /)).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(composer).toHaveCount(0);
  }
});
