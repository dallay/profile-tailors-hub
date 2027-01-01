import { expect, test } from "@playwright/test";
import { enroll } from "../fixtures/pt-hub.mjs";

const base = new URL(process.env.PT_HUB_SMOKE_URL);
test("Social sections show every channel, whichever one was being looked at, on desktop and mobile", async ({
  page,
}) => {
  test.setTimeout(180_000);
  // Step 1: Enroll a user and resolve their workspace publishing URL.
  await enroll(page, { name: "Social Channel User", email: "social-channel@example.test" });
  const socialHref = await page
    .getByRole("navigation", { name: "Products" })
    .getByRole("link", { name: "Social", exact: true })
    .getAttribute("href");
  const workspace = /\/w\/([0-9a-f-]{36})\/publishing/.exec(socialHref ?? "")?.[1];
  expect(workspace).toBeDefined();

  // Step 2: Verify section navigation drops the channel filter and hides unconfigured Threads across variants.
  const variants = [
    { name: "desktop-light-en", width: 1280, height: 900, theme: "light", language: "en" },
    { name: "desktop-dark-es", width: 1280, height: 900, theme: "dark", language: "es" },
    { name: "mobile-dark-en", width: 390, height: 844, theme: "dark", language: "en" },
    { name: "mobile-light-es", width: 390, height: 844, theme: "light", language: "es" },
  ];
  for (const variant of variants) {
    const english = variant.language === "en";
    await page.context().addCookies(
      ["language", "theme"].map((key) => ({
        name: `pt_${key}`,
        value: variant[key],
        url: base.origin,
      })),
    );
    await page.setViewportSize({ width: variant.width, height: variant.height });
    await page.goto(`/w/${workspace}/publishing?network=threads`);
    await expect(page.locator("html")).toHaveAttribute("lang", variant.language);
    await expect(page.locator("html")).toHaveAttribute("data-theme-mode", variant.theme);

    const queue = english ? "Queue" : "Cola";
    const navigation = page.getByRole("navigation", {
      name: english ? "Product navigation" : "Navegación del producto",
    });
    if (variant.width < 768) {
      await page.getByRole("button", { name: english ? "Toggle navigation" : "Alternar navegación" }).click();
    }
    // This server has not set Threads up, so the sidebar neither lists it nor offers to connect it.
    await expect(
      navigation.getByRole("button", { name: english ? "Connect Threads" : "Conectar Threads", exact: true }),
    ).toHaveCount(0);
    await navigation.getByRole("link", { name: queue, exact: true }).click();
    await expect(page).toHaveURL(new RegExp(`/w/${workspace}/publishing\\?view=queue$`));
    await expect(page.getByRole("heading", { name: queue, exact: true })).toBeVisible();
    if (variant.width < 768) {
      await page.getByRole("button", { name: english ? "Toggle navigation" : "Alternar navegación" }).click();
    }
    await expect(navigation.getByRole("link", { name: queue, exact: true })).toHaveAttribute("aria-current", "page");
    // This server has not set Threads up, so the sidebar neither lists it nor offers to connect it.
    await expect(
      navigation.getByRole("button", { name: english ? "Connect Threads" : "Conectar Threads", exact: true }),
    ).toHaveCount(0);
    if (process.env.SAAS_SCREENSHOT_DIR) {
      await page.screenshot({
        path: `${process.env.SAAS_SCREENSHOT_DIR}/social-channel-${variant.name}.png`,
      });
    }
  }
});
