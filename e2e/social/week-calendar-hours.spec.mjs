import { expect, test } from "@playwright/test";
import { enroll } from "../fixtures/pt-hub.mjs";
import { schedulePicker } from "../fixtures/social.mjs";
test("Social week calendar takes drafts for a drafts-only channel, closes past hours, and keeps the current hour open while it has time", async ({
  browser,
}) => {
  test.setTimeout(120_000);
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, timezoneId: "UTC" });
  try {
    const page = await context.newPage();
    await enroll(page, { name: "Social Week User", email: "social-week@example.test" });
    const socialHref = await page
      .getByRole("navigation", { name: "Products" })
      .getByRole("link", { name: "Social", exact: true })
      .getAttribute("href");
    const workspace = /\/w\/([0-9a-f-]{36})\/publishing/.exec(socialHref ?? "")?.[1];
    expect(workspace).toBeDefined();
    // Nothing connected, but Threads takes drafts here: the calendar stays open for them. With no channel
    // at all it locks; the WireMock journey covers that. The filter stays so LinkedIn can be left.
    await page.goto(`/w/${workspace}/publishing?view=week&network=linkedin`);
    await expect(page.locator("[data-calendar-slot]").first()).toBeVisible();
    await expect(page.getByText("Connect a channel to plan posts on the calendar.")).toHaveCount(0);
    await expect(page.locator("[data-calendar-slot]:not([disabled])").first()).toBeVisible();
    await expect(page.getByRole("group", { name: "Channel filter" })).toBeVisible();

    await page.goto(`/w/${workspace}/publishing?network=linkedin`);
    await page.getByRole("button", { name: "Connect simulator", exact: true }).click();
    await expect(page.getByRole("button", { name: "Disconnect", exact: true })).toBeVisible();

    // Wednesday 19:58: the 19:00 hour has no quarter left with five minutes' notice, 20:00 does.
    await page.clock.setFixedTime(new Date("2027-01-06T19:58:00Z"));
    await page.goto(`/w/${workspace}/publishing?view=week&network=linkedin`);
    const slot = (key) => page.locator(`[data-calendar-slot="${key}"]`);
    await expect(slot("2027-01-05-10")).toBeDisabled();
    await expect(slot("2027-01-06-19")).toBeDisabled();
    await expect(slot("2027-01-06-20")).toBeEnabled();
    await expect(slot("2027-01-06-20")).toHaveAccessibleName(/ at 8:15 PM: New$/);

    await slot("2027-01-06-20").hover();
    // The scrollbar shows only while the calendar scrolls.
    const calendar = page.getByRole("region", { name: "Weekly publishing calendar" });
    const hidden = "rgba(0, 0, 0, 0) rgba(0, 0, 0, 0)";
    await expect(calendar).toHaveCSS("scrollbar-color", hidden);
    await page.mouse.wheel(0, 40);
    await expect(calendar).not.toHaveCSS("scrollbar-color", hidden);
    await expect(calendar).toHaveCSS("scrollbar-color", hidden);
    await expect(slot("2027-01-06-20").getByText("New", { exact: true })).toBeVisible();
    await slot("2027-01-06-20").click();
    const composer = page.getByRole("dialog");
    await expect(schedulePicker(composer, true)).toHaveAttribute("data-value", "2027-01-06T20:15");
  } finally {
    await context.close();
  }
});
