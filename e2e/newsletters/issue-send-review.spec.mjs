import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { newsletterWorkspace } from "../fixtures/newsletters.mjs";
import { captureVariant, showVariant, socialVariants } from "../fixtures/social.mjs";
test("Newsletters review an issue before sending, block an empty audience and record what was confirmed", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  const workspace = await newsletterWorkspace(page, {
    name: "Newsletter Review User",
    email: "newsletter-review@example.test",
  });
  await page.goto(`/w/${workspace}/newsletters?tab=drafts`);
  await page.getByLabel("Subject", { exact: true }).fill("Synthetic review issue");
  await page.getByLabel("Content", { exact: true }).fill("A synthetic issue to review.");
  await page.getByRole("button", { name: "Save draft", exact: true }).click();
  const row = page.getByRole("button", { name: /Synthetic review issue/ });
  await expect(row).toHaveCount(1);

  // Send opens the server's review; nothing is sent from the list any more.
  await row.click();
  await page.getByRole("button", { name: "Review and send", exact: true }).click();
  await expect(page).toHaveURL(new RegExp(`/w/${workspace}/newsletters/campaigns/[0-9a-f-]{36}/review$`));
  const reviewUrl = new URL(page.url()).pathname;
  await expect(page.getByRole("heading", { level: 1, name: "Review before sending" })).toBeVisible();
  const blockers = page.getByRole("region", { name: "Blockers" });
  await expect(blockers.getByText("No one would receive this issue")).toBeVisible();
  await expect(page.getByRole("region", { name: "Recommendations" }).getByText("Sent from the platform sender")).toBeVisible();
  await expect(page.getByTestId("newsletter-review-summary")).toContainText("Recipients now (estimate)0");
  await expect(page.getByRole("checkbox", { name: /recipients now/ })).toBeDisabled();
  await expect(page.getByRole("button", { name: "Send now", exact: true })).toBeDisabled();
  const blockedAudit = await new AxeBuilder({ page }).analyze();
  expect(blockedAudit.violations).toEqual([]);
  await captureVariant(page, "newsletters-review-blocked-desktop-light-en");

  // The blocker links to the step that fixes it.
  await blockers.getByRole("link", { name: "Go to subscribers", exact: true }).click();
  await expect(page).toHaveURL(/tab=subscribers/);
  await page.getByLabel("Email", { exact: true }).fill("review-reader@example.test");
  await page.getByLabel("Consent evidence", { exact: true }).fill("Synthetic review consent");
  await page.getByLabel("I have permission to send this person newsletters.").check();
  await page.getByRole("button", { name: "Add subscriber", exact: true }).click();
  await expect(page.getByText("review-reader@example.test")).toBeVisible();

  await page.goto(reviewUrl);
  await expect(page.getByRole("region", { name: "Blockers" })).toHaveCount(0);
  await expect(page.getByTestId("newsletter-review-summary")).toContainText("Recipients now (estimate)1");
  const readyAudit = await new AxeBuilder({ page }).analyze();
  expect(readyAudit.violations).toEqual([]);
  await captureVariant(page, "newsletters-review-ready-desktop-light-en");
  for (const variant of [socialVariants[1], socialVariants[2]]) {
    const english = await showVariant(page, variant, reviewUrl);
    await expect(
      page.getByRole("heading", { level: 1, name: english ? "Review before sending" : "Revisar antes de enviar" }),
    ).toBeVisible();
    await captureVariant(page, `newsletters-review-ready-${variant.name}`);
  }
  await showVariant(page, socialVariants[0], reviewUrl);

  // Someone subscribes in another tab while this review is open: it no longer shows who would
  // receive the issue, so the server refuses it and nothing is sent.
  const send = page.getByRole("button", { name: "Send now", exact: true });
  await expect(send).toBeDisabled();
  const other = await page.context().newPage();
  await other.goto(`/w/${workspace}/newsletters?tab=subscribers`);
  await other.getByLabel("Email", { exact: true }).fill("late-reader@example.test");
  await other.getByLabel("Consent evidence", { exact: true }).fill("Synthetic late consent");
  await other.getByLabel("I have permission to send this person newsletters.").check();
  await other.getByRole("button", { name: "Add subscriber", exact: true }).click();
  await expect(other.getByText("late-reader@example.test")).toBeVisible();
  await other.close();
  await page
    .getByRole("checkbox", { name: /Send “Synthetic review issue” from Platform default sender to up to 1 recipients now/ })
    .check();
  await send.click();
  await expect(page.getByRole("alert").filter({ hasText: "That review was out of date" })).toBeVisible();
  await expect(page).toHaveURL(new RegExp(`${reviewUrl}$`));
  await captureVariant(page, "newsletters-review-stale-desktop-light-en");

  // The page now shows a fresh review with the new count; the owner acknowledges it again.
  await expect(page.getByTestId("newsletter-review-summary")).toContainText("Recipients now (estimate)2");
  await expect(page.getByText(/from Platform default sender to up to 2 recipients now/)).toBeVisible();
  await expect(page.locator("#newsletter-review-understood")).not.toBeChecked();
  await page.locator("#newsletter-review-understood").check();
  await send.click();
  await expect(page).toHaveURL(/tab=issues/);
  await expect(page.getByText("Campaign queued.")).toBeVisible();

  await page.goto(reviewUrl.replace(/\/review$/, ""));
  await expect(page.getByText("Queued", { exact: true })).toBeVisible();
  const confirmation = page.getByTestId("newsletter-confirmation");
  await expect(confirmation).toContainText("Recipients2");
  await expect(confirmation).toContainText("Platform default sender");
  await expect(confirmation).toContainText("Reviewed revision1");
  await expect(page.getByRole("link", { name: "Review before sending", exact: true })).toHaveCount(0);
  await captureVariant(page, "newsletters-issue-confirmed-desktop-light-en");

  // A sent issue has nothing left to review.
  const gone = await page.goto(reviewUrl);
  expect(gone?.status()).toBe(404);
});
