import { expect, test } from "@playwright/test";
import { captureVariant, showVariant, socialVariants, startSocial } from "../fixtures/social.mjs";
test.describe("Social month calendar", () => {
  // The calendar groups posts by the browser's time zone, so the fixture times and the page agree.
  test.use({ timezoneId: "UTC" });

  test("folds busy days and counts drafts without a date", async ({ page }) => {
    test.setTimeout(150_000);
    const { workspace, send, idea } = await startSocial(page, {
      name: "Social Calendar User",
      email: "social-calendar@example.test",
    });
    await send("connect", { data: {} });
    const tomorrow = new Date();
    tomorrow.setUTCDate(tomorrow.getUTCDate() + 1);
    tomorrow.setUTCHours(10, 0, 0, 0);
    // Five posts in the same hour: the month shows three, the week's hour shows two.
    for (let index = 1; index <= 5; index += 1) {
      const due = tomorrow.getTime() / 1000 + index * 600;
      const data = { request_key: `busy-day-${index}`, action: "schedule", body: `Busy day post ${index}`, due };
      await send("posts", { data: { ...data, zone: "UTC", driver: "simulated", expected_delivery_target: "simulated" } });
    }
    await send("posts", { data: { request_key: "undated-draft", action: "save", body: "Draft waiting for a time" } });
    await idea({ request_key: "undated-idea", title: "Idea without a time", body: "" });

    const wide = { name: "wide-dark-en", width: 1600, height: 900, theme: "dark", language: "en" };
    for (const variant of [...socialVariants, wide]) {
      const english = await showVariant(page, variant, `/w/${workspace}/publishing?view=month&network=linkedin`);
      const busy = page.getByRole("button", { name: /Busy day post/ });
      await expect(busy).toHaveCount(3);
      // The button's name starts with its visible text, so speech input can reach it.
      const more = page.getByRole("button", {
        name: english ? /^\+2 more posts on .*; open the week$/ : /^\+2 más publicaciones el .*; abrir la semana$/,
      });
      await expect(more).toContainText(english ? "+2 more" : "+2 más");
      // Ideas are not drafts: only the draft is counted, and the calendar links to Drafts for it.
      await expect(page.getByText(english ? "1 draft without a date." : "1 borrador sin fecha.")).toBeVisible();
      await expect(page.getByRole("button", { name: english ? "Open Drafts" : "Abrir Borradores" })).toBeVisible();
      expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
      await captureVariant(page, `social-calendar-${variant.name}`);

      await more.click();
      // The week opens with its window, so the calendar never waits for a second request.
      await expect(page).toHaveURL(/view=week&network=linkedin&from=\d+&to=\d+&zone=/);
      // A crowded hour shows one post and the link to the rest, so nothing spills into the next hour.
      await expect(busy).toHaveCount(1);
      const hourMore = page.getByRole("button", {
        name: english ? /^\+4 more scheduled posts$/ : /^\+4 publicaciones programadas más$/,
      });
      await expect(hourMore).toHaveAttribute("aria-expanded", "false");
      await hourMore.click();
      await expect(busy).toHaveCount(5);
      const fewer = page.getByRole("button", { name: english ? "Show fewer" : "Mostrar menos" });
      await expect(fewer).toHaveAttribute("aria-expanded", "true");
      await busy.first().evaluate((entry) => entry.scrollIntoView({ block: "center" }));
      await captureVariant(page, `social-week-expanded-${variant.name}`);
      // A scheduled post opens beside itself; Edit takes it to the composer.
      await busy.nth(4).click();
      const details = page.getByRole("dialog", { name: english ? /^Post by / : /^Publicación de / });
      await expect(details).toContainText("Busy day post 5");
      await details.getByRole("button", { name: english ? "Edit post" : "Editar publicación" }).click();
      await expect(page.getByRole("dialog").getByLabel(english ? "Post text" : "Texto")).toHaveValue("Busy day post 5");
      await page.keyboard.press("Escape");

      // The calendar sends undated drafts to Drafts, where they open as before.
      await page.goto(`/w/${workspace}/publishing?view=month&network=linkedin`);
      await page.getByRole("button", { name: english ? "Open Drafts" : "Abrir Borradores" }).click();
      await expect(page).toHaveURL(/view=drafts/);
      await page.getByRole("button", { name: /Draft waiting for a time/ }).click();
      await expect(page.getByRole("dialog").getByLabel(english ? "Post text" : "Texto")).toHaveValue(
        "Draft waiting for a time",
      );
      await page.keyboard.press("Escape");
    }
  });
});
