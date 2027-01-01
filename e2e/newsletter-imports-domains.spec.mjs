import { expect, test } from "@playwright/test";
import { enroll } from "./fixtures/pt-hub.mjs";

const base = new URL(process.env.PT_HUB_SMOKE_URL);

test("Newsletters: preview and commit subscriber CSV import with row errors, and manage sending domains", async ({
  page,
}) => {
  test.setTimeout(120_000);
  await page.context().addCookies([
    { name: "pt_theme", value: "light", url: base.origin },
    { name: "pt_language", value: "en", url: base.origin },
  ]);
  await page.setViewportSize({ width: 1280, height: 900 });
  await enroll(page, { name: "Newsletter Ops", email: "newsletter-ops@example.test" });

  // Open Newsletters -> Subscribers and upload a CSV containing valid, duplicate, invalid, and unsubscribed rows.
  await page
    .getByRole("navigation", { name: "Products" })
    .getByRole("link", { name: "Newsletters", exact: true })
    .click();
  const productNavigation = page.getByRole("navigation", { name: "Product navigation" });
  await productNavigation.getByRole("link", { name: "Subscribers", exact: true }).click();
  await expect(page).toHaveURL(/\/newsletters\?.*tab=subscribers/);

  const csvBody = [
    "email,status",
    "alice.import@example.test,subscribed",
    "alice.import@example.test,subscribed",
    "not-an-email,subscribed",
    "bob.import@example.test,unsubscribed",
  ].join("\n");

  await page.locator("#csv-import-file").setInputFiles({
    name: "subscribers.csv",
    mimeType: "text/csv",
    buffer: Buffer.from(csvBody, "utf8"),
  });

  // Preview the CSV dry-run and verify counts plus excluded row details.
  await page.getByRole("button", { name: "Preview CSV", exact: true }).click();
  await expect(page.getByRole("heading", { name: /Dry-run preview · subscribers\.csv/ })).toBeVisible();
  await expect(page.getByText("Excluded or invalid rows (3)", { exact: true })).toBeVisible();
  await expect(page.getByText(/not-an-email/).first()).toBeVisible();
  await expect(page.getByText("Invalid email", { exact: true }).first()).toBeVisible();
  await expect(page.getByText("Duplicate in file", { exact: true }).first()).toBeVisible();

  // Confirm batch consent and commit the subscriber CSV import.
  await page.locator("#csv-import-consent-source").fill("Smoke test double opt-in export");
  await page.locator("#csv-import-confirmed").check();
  await page.getByRole("button", { name: "Confirm and start import", exact: true }).click();

  // Wait for the background worker to finish processing the import job.
  await expect
    .poll(
      async () => {
        const refreshButton = page.getByRole("button", { name: "Refresh", exact: true });
        if (await refreshButton.isEnabled()) {
          await refreshButton.click();
        }
        return await page.getByText("Completed", { exact: true }).isVisible();
      },
      { timeout: 30_000, intervals: [1000, 1500, 2000], message: "CSV import job reaches Completed status" },
    )
    .toBe(true);

  // Inspect row errors inline and verify the errors CSV download endpoint succeeds.
  await page.getByRole("button", { name: "View row errors (3)", exact: true }).click();
  await expect(page.getByText(/Row 4: not-an-email/)).toBeVisible();

  const errorsResponsePromise = page.waitForResponse(
    (response) => response.url().includes("/subscriber-imports/") && response.url().includes("/errors"),
  );
  await page.getByRole("button", { name: "Download errors CSV", exact: true }).click();
  const errorsResponse = await errorsResponsePromise;
  expect(errorsResponse.status()).toBe(200);
  const errorsCsv = await errorsResponse.text();
  expect(errorsCsv).toContain("not-an-email");

  // Confirm the eligible subscriber was imported into the publication.
  await page.reload();
  await expect(page.getByText("alice.import@example.test", { exact: true })).toBeVisible();

  // Configure a workspace Resend key on Sending settings so Domains can be managed against the local stub.
  await productNavigation.getByRole("link", { name: "Sending", exact: true }).click();
  await expect(page).toHaveURL(/\/newsletters\?.*tab=sending/);
  await page.locator("#resend-api-key").fill("re_smoke_test_9999");
  await page.getByRole("button", { name: "Save Resend key", exact: true }).click();
  await expect(page.getByText("Resend key on file: ending in")).toBeVisible();
  await expect(page.getByText("9999", { exact: true })).toBeVisible();

  // Create, verify, refresh, and delete a sending domain on /w/{workspace}/newsletters?tab=domains.
  await productNavigation.getByRole("link", { name: "Domains", exact: true }).click();
  await expect(page).toHaveURL(/\/newsletters\?.*tab=domains/);
  await expect(page.getByText("No sending domains yet", { exact: true })).toBeVisible();

  await page.getByRole("button", { name: "Add domain", exact: true }).click();
  const domainDialog = page.getByRole("dialog", { name: "Add sending domain" });
  await domainDialog.locator("#newsletter-domain-name").fill("news.example.test");
  await domainDialog.locator("#newsletter-domain-region").selectOption("us-east-1");
  await domainDialog.getByRole("button", { name: "Add domain", exact: true }).click();
  await expect(domainDialog).toBeHidden();

  const domainCard = page.locator("article").filter({ hasText: "news.example.test" });
  await expect(domainCard).toBeVisible();
  await expect(domainCard).toContainText("Pending verification");
  await expect(domainCard).toContainText("send.news.example.test");
  await expect(domainCard).toContainText("v=spf1 include:amazonses.com ~all");

  await domainCard.getByRole("button", { name: "Verify domain", exact: true }).click();
  await expect(domainCard).toContainText("Verified");

  await domainCard.getByRole("button", { name: "Refresh status", exact: true }).click();
  await expect(domainCard).toContainText("Verified");

  await domainCard.getByRole("button", { name: "Delete domain", exact: true }).click();
  const confirmDialog = page.getByRole("alertdialog");
  await expect(confirmDialog).toContainText("Delete sending domain news.example.test?");
  await confirmDialog.getByRole("button", { name: "Delete domain", exact: true }).click();
  await expect(confirmDialog).toBeHidden();
  await expect(page.getByText("No sending domains yet", { exact: true })).toBeVisible();
});
