import { expect, test } from "@playwright/test";
import { captureVariant, showVariant, socialVariants, startSocial } from "../fixtures/social.mjs";
test("Social post lists show their counts and keep the channel", async ({ page }) => {
  test.setTimeout(150_000);
  // Step 1: Enroll a user, configure a future slot, and seed two drafts, one queued post, and one idea.
  const { workspace, send, idea } = await startSocial(page, { name: "Social Lists User", email: "social-lists@example.test" });
  // The only slot is three days ahead (Monday is 1), so the queued post cannot fall due mid-test.
  const weekday = ((new Date().getUTCDay() + 3) % 7) || 7;
  const form = { time_zone: "UTC", enabled: "true", "slots[0][weekday]": String(weekday), "slots[0][local_time]": "08:00" };
  await send("schedule", { form });
  await send("connect", { data: {} });
  for (const [key, action] of [
    ["list-draft-a", "save"],
    ["list-draft-b", "save"],
    ["list-queued", "queue"],
  ]) {
    const data = { request_key: key, action, body: `Post ${key}`, driver: "simulated", expected_delivery_target: "simulated" };
    await send("posts", { data });
  }
  await idea({ request_key: "list-idea", title: "Post list-idea", body: "" });

  // Step 2: Verify list tab counts, channel preservation, and navigation across desktop/mobile variants.
  for (const variant of socialVariants) {
    const english = await showVariant(page, variant, `/w/${workspace}/publishing?view=drafts&network=linkedin`);
    const lists = page.getByRole("navigation", { name: english ? "Post lists" : "Listas de publicaciones" });
    const tab = (en, es) => lists.getByRole("link", { name: new RegExp(`^${english ? en : es} \\d+$`) });
    await expect(tab("Queue", "Cola")).toHaveText(/1$/);
    await expect(tab("Drafts", "Borradores")).toHaveText(/2$/);
    await expect(tab("Sent", "Enviadas")).toHaveText(/0$/);
    await expect(tab("Needs attention", "Por revisar")).toHaveText(/0$/);
    await expect(tab("All posts", "Todas")).toHaveText(/3$/);
    await expect(tab("Drafts", "Borradores")).toHaveAttribute("aria-current", "page");
    // Ideas live on the Ideas board, so no tab counts or lists them.
    await expect(page.getByRole("button", { name: /Post list-idea/ })).toHaveCount(0);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    await captureVariant(page, `social-lists-${variant.name}`);

    await tab("Queue", "Cola").click();
    await expect(page).toHaveURL(/view=queue&network=linkedin$/);
    await expect(tab("Queue", "Cola")).toHaveAttribute("aria-current", "page");
    await expect(page.getByRole("button", { name: /Post list-queued/ })).toBeVisible();

    await tab("Needs attention", "Por revisar").click();
    await expect(page).toHaveURL(/view=attention&network=linkedin$/);
    await expect(tab("Needs attention", "Por revisar")).toHaveAttribute("aria-current", "page");
    await expect(
      page.getByRole("heading", { name: english ? "Nothing needs attention" : "Nada por revisar" }),
    ).toBeVisible();
  }
});
