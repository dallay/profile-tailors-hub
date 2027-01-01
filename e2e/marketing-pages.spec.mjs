import { expect, test } from "@playwright/test";

const marketingBase = new URL(process.env.MARKETING_SMOKE_URL);
const sampleSlug = "2026-10-09-workspace-shortlinks-and-click-analytics";

test("Marketing pages: changelog index, changelog detail, and legal routes render cleanly in EN and ES", async ({
  page,
}) => {
  test.setTimeout(90_000);
  const consoleErrors = [];
  const pageErrors = [];
  page.on("console", (msg) => {
    if (msg.type() === "error") consoleErrors.push(msg.text());
  });
  page.on("pageerror", (error) => {
    pageErrors.push(error.message);
  });

  // Step 1: Visit EN and ES changelog indexes and click through to a changelog detail page.
  for (const locale of [
    { lang: "en", indexPath: "/changelog/", detailPath: `/changelog/${sampleSlug}/` },
    { lang: "es", indexPath: "/es/changelog/", detailPath: `/es/changelog/${sampleSlug}/` },
  ]) {
    const indexResponse = await page.goto(new URL(locale.indexPath, marketingBase).toString());
    expect(indexResponse?.status(), `${locale.indexPath} HTTP status`).toBe(200);
    await expect(page.locator("html")).toHaveAttribute("lang", locale.lang);
    await expect(page.locator("main h1").first()).toBeVisible();

    const detailLink = page.locator(`main a[href="${locale.detailPath}"]`).first();
    await expect(detailLink).toBeVisible();
    await detailLink.click();
    await expect(page).toHaveURL(new RegExp(`${locale.detailPath.replaceAll("/", "\\/")}$`));
    await expect(page.locator("html")).toHaveAttribute("lang", locale.lang);
    await expect(page.locator("main h1").first()).toBeVisible();
  }

  // Step 2: Visit all legal and accessibility routes in both EN and ES.
  const routes = [
    { lang: "en", path: "/privacy/" },
    { lang: "en", path: "/terms/" },
    { lang: "en", path: "/cookies/" },
    { lang: "en", path: "/acceptable-use/" },
    { lang: "en", path: "/accessibility/" },
    { lang: "es", path: "/es/privacy/" },
    { lang: "es", path: "/es/terms/" },
    { lang: "es", path: "/es/cookies/" },
    { lang: "es", path: "/es/acceptable-use/" },
    { lang: "es", path: "/es/accessibility/" },
  ];

  for (const route of routes) {
    const response = await page.goto(new URL(route.path, marketingBase).toString());
    expect(response?.status(), `${route.path} HTTP status`).toBe(200);
    await expect(page.locator("html")).toHaveAttribute("lang", route.lang);
    const heading = page.locator("main h1").first();
    await expect(heading).toBeVisible();
    expect((await heading.textContent())?.trim().length ?? 0).toBeGreaterThan(0);
    expect((await page.locator("main").innerText()).trim().length).toBeGreaterThan(50);
  }

  expect(consoleErrors).toEqual([]);
  expect(pageErrors).toEqual([]);
});
