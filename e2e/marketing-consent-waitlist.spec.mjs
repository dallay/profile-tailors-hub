import { expect, test } from "@playwright/test";

const marketingBase = new URL(process.env.MARKETING_SMOKE_URL);
const hubBase = new URL(process.env.PT_HUB_SMOKE_URL);

test("Marketing consent and waitlist: ConsentBanner persists choices and waitlist shows validation and API errors in EN and ES", async ({
  page,
}) => {
  test.setTimeout(90_000);
  await page.setViewportSize({ width: 1280, height: 900 });

  // Part 1: ConsentBanner reject-all, accept-all, and customize toggle persistence in localStorage (EN).
  await page.goto(marketingBase.origin);
  await page.evaluate(() => localStorage.removeItem("pt-consent"));
  await page.reload();

  const banner = page.getByTestId("consent-banner");
  await expect(banner).toBeVisible();
  await banner.locator("[data-consent-reject-all]").click();
  await expect(banner).toBeHidden();
  const rejected = await page.evaluate(() => JSON.parse(localStorage.getItem("pt-consent") ?? "null"));
  expect(rejected?.categories).toEqual({ necessary: true, analytics: false });

  // Clear consent and verify accept-all persists analytics=true across reloads.
  await page.evaluate(() => localStorage.removeItem("pt-consent"));
  await page.reload();
  await expect(banner).toBeVisible();
  await banner.locator("[data-consent-accept-all]").click();
  await expect(banner).toBeHidden();
  const accepted = await page.evaluate(() => JSON.parse(localStorage.getItem("pt-consent") ?? "null"));
  expect(accepted?.categories).toEqual({ necessary: true, analytics: true });

  // Clear consent, open customize panel, toggle analytics switch off, and save preferences.
  await page.evaluate(() => localStorage.removeItem("pt-consent"));
  await page.reload();
  await expect(banner).toBeVisible();
  const customizeBtn = banner.locator("[data-consent-customize]");
  await customizeBtn.click();
  await expect(customizeBtn).toHaveAttribute("aria-expanded", "true");
  const analyticsToggle = banner.locator("[data-consent-analytics]");
  await expect(analyticsToggle).toBeVisible();
  const initialChecked = await analyticsToggle.getAttribute("aria-checked");
  await analyticsToggle.click();
  const toggledChecked = initialChecked === "true" ? "false" : "true";
  await expect(analyticsToggle).toHaveAttribute("aria-checked", toggledChecked);
  await banner.locator("[data-consent-save]").click();
  await expect(banner).toBeHidden();

  await page.reload();
  await expect(banner).toBeHidden();
  const customized = await page.evaluate(() => JSON.parse(localStorage.getItem("pt-consent") ?? "null"));
  expect(customized?.categories).toEqual({ necessary: true, analytics: toggledChecked === "true" });

  // Part 2: Waitlist negative validation in EN (malformed email, empty email, unchecked consent API rejection, and API error feedback).
  const waitlistRequests = [];
  page.on("request", (request) => {
    if (request.url().includes("/api/waitlists/")) {
      waitlistRequests.push(request.url());
    }
  });

  const enForm = page.locator("[data-waitlist-form]").first();
  await expect(enForm).toHaveAttribute("data-waitlist-ready", "true");

  // Malformed email is rejected client-side without sending a network request.
  await enForm.locator("[data-waitlist-email]").fill("not-an-email");
  await enForm.locator("[data-waitlist-submit]").click();
  await expect(enForm.locator("[data-waitlist-email]")).toHaveAttribute("aria-invalid", "true");
  await expect(enForm.locator("[data-waitlist-error]")).toBeVisible();
  await expect(enForm.locator("[data-waitlist-error]")).toHaveText("Please enter a valid email.");
  expect(waitlistRequests).toEqual([]);

  // Empty email is also rejected client-side.
  await enForm.locator("[data-waitlist-email]").fill("");
  await enForm.locator("[data-waitlist-submit]").click();
  await expect(enForm.locator("[data-waitlist-error]")).toHaveText("Please enter a valid email.");
  expect(waitlistRequests).toEqual([]);

  // Unchecked early-access consent is rejected by the Hub waitlist API with 422.
  const uncheckedConsentResponse = await page.request.post(
    `${hubBase.origin}/api/waitlists/profile-tailors-launch/entries`,
    {
      data: {
        email: "no-consent@example.test",
        locale: "en",
        consent: { earlyAccess: false, marketing: false },
      },
    },
  );
  expect(uncheckedConsentResponse.status()).toBe(422);

  // API 500 failure surfaces inline generic error feedback; 429 surfaces rate-limit feedback.
  await page.route("**/api/waitlists/*/entries", (route) =>
    route.fulfill({ status: 500, contentType: "application/json", body: JSON.stringify({ error: "server" }) }),
  );
  await enForm.locator("[data-waitlist-email]").fill("api-fail@example.test");
  await enForm.locator("[data-waitlist-submit]").click();
  await expect(enForm.locator("[data-waitlist-error]")).toBeVisible();
  await expect(enForm.locator("[data-waitlist-error]")).toHaveText("Could not register you. Please try again.");
  await expect(enForm.locator("[data-waitlist-success]")).toBeHidden();

  await page.unroute("**/api/waitlists/*/entries");
  await page.route("**/api/waitlists/*/entries", (route) =>
    route.fulfill({ status: 429, contentType: "application/json", body: JSON.stringify({ error: "rate_limited" }) }),
  );
  await enForm.locator("[data-waitlist-submit]").click();
  await expect(enForm.locator("[data-waitlist-error]")).toHaveText("Too many requests. Try again in a minute.");

  // Part 3: Spanish ConsentBanner controls and waitlist validation / API error feedback on /es/.
  await page.unroute("**/api/waitlists/*/entries");
  await page.goto(new URL("/es/", marketingBase).toString());
  await page.evaluate(() => localStorage.removeItem("pt-consent"));
  await page.reload();

  const esBanner = page.getByTestId("consent-banner");
  await expect(esBanner).toBeVisible();
  await expect(esBanner.getByRole("button", { name: "Rechazar todas", exact: true })).toBeVisible();
  await esBanner.locator("[data-consent-reject-all]").click();
  await expect(esBanner).toBeHidden();

  const esForm = page.locator("[data-waitlist-form]").first();
  await expect(esForm).toHaveAttribute("data-waitlist-ready", "true");
  await esForm.locator("[data-waitlist-email]").fill("correo-invalido");
  await esForm.locator("[data-waitlist-submit]").click();
  await expect(esForm.locator("[data-waitlist-error]")).toHaveText("Introduce un correo válido.");

  await page.route("**/api/waitlists/*/entries", (route) =>
    route.fulfill({ status: 500, contentType: "application/json", body: JSON.stringify({ error: "server" }) }),
  );
  await esForm.locator("[data-waitlist-email]").fill("fallo-api@example.test");
  await esForm.locator("[data-waitlist-submit]").click();
  await expect(esForm.locator("[data-waitlist-error]")).toHaveText("No se pudo registrar. Inténtalo de nuevo.");
});
