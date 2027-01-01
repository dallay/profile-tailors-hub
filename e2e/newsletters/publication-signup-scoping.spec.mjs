import { expect, test } from "@playwright/test";
import { enroll } from "../fixtures/pt-hub.mjs";

const base = new URL(process.env.PT_HUB_SMOKE_URL);
test("Newsletters selects a publication and keeps its public signup form scoped", async ({
  page,
}) => {
  // Step 1: Enroll a user, open Newsletters, and capture the default publication ID.
  await page.setViewportSize({ width: 1280, height: 900 });
  await enroll(page, {
    name: "Publication Selector User",
    email: "publication-selector@example.test",
  });
  await page.goto("/");

  await page
    .getByRole("navigation", { name: "Products" })
    .getByRole("link", { name: "Newsletters", exact: true })
    .click();
  await expect(page).toHaveURL(/\/newsletters$/);
  await expect(page.getByRole("heading", { name: "Overview", exact: true })).toBeVisible();
  const productNavigation = page.getByRole("navigation", { name: "Product navigation" });
  await expect(productNavigation.getByRole("link", { name: "Overview", exact: true })).toHaveAttribute(
    "aria-current",
    "page",
  );
  await productNavigation.getByRole("link", { name: "Forms", exact: true }).click();
  const mainFormHref = await page
    .getByRole("link", { name: "Open public form", exact: true })
    .getAttribute("href");
  const mainPublicationId = new URL(mainFormHref ?? "/", base).searchParams.get("publicationId");
  expect(mainPublicationId).not.toBeNull();
  await productNavigation.getByRole("link", { name: "Issues", exact: true }).click();
  await expect(page).toHaveURL(/tab=issues/);
  await expect(page.getByRole("heading", { name: "Issues", exact: true })).toBeVisible();
  const selector = page.getByRole("combobox", { name: "Publication" });
  await expect(selector).toHaveValue(mainPublicationId);

  // Step 2: Create a second publication and seed a draft, recommendation, and custom appearance.
  await page.getByRole("button", { name: "New publication", exact: true }).click();
  const publicationDialog = page.getByRole("dialog");
  await expect(publicationDialog).toBeVisible();
  await expect(
    publicationDialog.getByRole("heading", { name: "New publication", exact: true }),
  ).toBeVisible();
  await expect(publicationDialog.locator("#publication-name")).toBeVisible();
  await publicationDialog.getByLabel("Publication name", { exact: true }).fill("Backend Signals");
  const createPublicationButton = publicationDialog.getByRole("button", {
    name: "Create publication",
    exact: true,
  });
  await createPublicationButton.focus();
  await expect(createPublicationButton).toBeFocused();
  await page.keyboard.press("Enter");
  const backendPublicationId = await page
    .locator("#newsletter-publication option")
    .filter({ hasText: "Backend Signals" })
    .getAttribute("value");
  expect(backendPublicationId).not.toBeNull();
  await expect(page).toHaveURL(new RegExp(`publicationId=${backendPublicationId}(?:&|$)`));
  await expect(page.getByRole("combobox", { name: "Publication" })).toHaveValue(
    backendPublicationId,
  );

  await page.getByLabel("Subject", { exact: true }).fill("Signals draft");
  await page.getByLabel("Content", { exact: true }).fill("A private draft for Backend Signals.");
  await page.getByRole("button", { name: "Save draft", exact: true }).click();
  await expect(page).toHaveURL(/tab=drafts/);
  await expect(page.getByText("Signals draft", { exact: true })).toBeVisible();

  await productNavigation.getByRole("link", { name: "Recommendations", exact: true }).click();
  await page.getByRole("button", { name: "Add recommendation", exact: true }).click();
  const recommendationDialog = page.getByRole("dialog");
  await recommendationDialog
    .getByLabel("Newsletter name", { exact: true })
    .fill("The Example Letter");
  await recommendationDialog
    .getByLabel("HTTPS URL", { exact: true })
    .fill("https://example.test/newsletter");
  await recommendationDialog
    .getByLabel("Description", { exact: true })
    .fill("A related newsletter.");
  await recommendationDialog
    .getByRole("button", { name: "Save recommendation", exact: true })
    .click();
  await expect(page.getByText("The Example Letter", { exact: true })).toBeVisible();

  await productNavigation.getByRole("link", { name: "Appearance", exact: true }).click();
  await page.getByLabel("Description", { exact: true }).fill("A publication for backend signals.");
  await page.getByLabel("Accent color hex", { exact: true }).fill("#123456");
  await page.getByRole("button", { name: "Save appearance", exact: true }).click();
  await expect(page.getByText("Appearance saved.", { exact: true })).toBeVisible();
  await productNavigation.getByRole("link", { name: "Pages", exact: true }).click();
  const archiveUrl = await page
    .getByRole("link", { name: "Open public archive", exact: true })
    .getAttribute("href");
  expect(archiveUrl).toContain("/newsletters/publications/");
  const archive = await page.context().newPage();
  await archive.goto(new URL(archiveUrl ?? "/", base).toString());
  await expect(
    archive.getByRole("heading", { name: "Backend Signals", exact: true }),
  ).toBeVisible();
  await expect(
    archive.getByText("A publication for backend signals.", { exact: true }),
  ).toBeVisible();
  await expect(
    archive.getByRole("heading", { name: "No issues published yet", exact: true }),
  ).toBeVisible();
  await expect(
    archive.getByRole("link", { name: "The Example Letter", exact: true }),
  ).toHaveAttribute("href", "https://example.test/newsletter");
  await expect(archive.locator('header > span[aria-hidden="true"]')).toHaveCSS(
    "background-color",
    "rgb(18, 52, 86)",
  );
  await archive.close();

  // Step 3: Verify the public signup form enforces consent and scopes signups to the selected publication.
  await productNavigation.getByRole("link", { name: "Forms", exact: true }).click();
  await expect(page).toHaveURL(/tab=forms/);
  const publicForm = await page
    .getByRole("link", { name: "Open public form", exact: true })
    .getAttribute("href");
  expect(publicForm).toMatch(/publicationId=[0-9a-f-]{36}/);
  const publicPage = await page.context().newPage();
  await publicPage.goto(new URL(publicForm ?? "/", base).toString());
  await expect(
    publicPage.getByRole("heading", { name: "Subscribe to Backend Signals", exact: true }),
  ).toBeVisible();
  await publicPage.getByLabel("Email", { exact: true }).fill("public-reader@example.test");
  const consent = publicPage.getByRole("checkbox", { name: "I agree to receive this newsletter." });
  await expect(consent).not.toBeChecked();
  await publicPage.getByRole("button", { name: "Subscribe", exact: true }).click();
  await expect(publicPage.getByRole("output")).toHaveCount(0);
  await consent.check();
  await publicPage.getByRole("button", { name: "Subscribe", exact: true }).click();
  await expect(publicPage.getByRole("status")).toContainText("If this address can subscribe");
  await publicPage.close();

  // Step 4: Exercise templates, subscribers, referrals, segments, sequences, and workflows for the publication.
  await productNavigation.getByRole("link", { name: "Templates", exact: true }).click();
  await expect(page).toHaveURL(/tab=templates/);
  await page.getByRole("button", { name: "New template", exact: true }).click();
  const templateDialog = page.getByRole("dialog");
  await templateDialog.getByLabel("Template name", { exact: true }).fill("Reusable intro");
  await templateDialog.getByLabel("Subject", { exact: true }).fill("Hello from the template");
  await templateDialog.getByLabel("Content", { exact: true }).fill("Reusable publication content.");
  await templateDialog.getByRole("button", { name: "Save template", exact: true }).click();
  await expect(page.getByText("Reusable intro", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Use template", exact: true }).click();
  await expect(page).toHaveURL(/tab=drafts/);
  await expect(page.getByLabel("Subject", { exact: true })).toHaveValue("Hello from the template");
  await expect(page.getByLabel("Content", { exact: true })).toHaveValue(
    "Reusable publication content.",
  );
  await page.getByRole("button", { name: "Save draft", exact: true }).click();

  await productNavigation.getByRole("link", { name: "Subscribers", exact: true }).click();
  await page.getByLabel("Email", { exact: true }).fill("audience@example.test");
  await page.getByLabel("Consent evidence", { exact: true }).fill("Documented website signup");
  await page.getByLabel("I have permission to send this person newsletters.").check();
  await page.getByRole("button", { name: "Add subscriber", exact: true }).click();
  await expect(page.getByText("audience@example.test", { exact: true })).toBeVisible();

  await productNavigation.getByRole("link", { name: "Referrals", exact: true }).click();
  await expect(page).toHaveURL(/tab=referrals/);
  const referralCard = page.locator("article").filter({ hasText: "audience@example.test" });
  await expect(referralCard).toContainText("0 confirmed referrals");
  const referralHref = await referralCard
    .getByRole("link", { name: "Open referral form", exact: true })
    .getAttribute("href");
  expect(new URL(referralHref ?? "/", base).searchParams.get("ref")).toBeTruthy();

  await productNavigation.getByRole("link", { name: "Segments", exact: true }).click();
  await page.getByRole("button", { name: "New segment", exact: true }).click();
  const segmentDialog = page.getByRole("dialog");
  await segmentDialog.getByLabel("Segment name", { exact: true }).fill("Website signups");
  await segmentDialog
    .getByLabel("Consent source", { exact: true })
    .fill("Documented website signup");
  await segmentDialog.getByRole("button", { name: "Save segment", exact: true }).click();
  await expect(page.getByText("Website signups", { exact: true })).toBeVisible();
  await page.getByRole("link", { name: "View subscribers", exact: true }).click();
  await expect(page).toHaveURL(/segmentId=[0-9a-f-]{36}&tab=subscribers/);
  await expect(page.getByText("Website signups", { exact: true })).toBeVisible();
  await expect(page.getByText("audience@example.test", { exact: true })).toBeVisible();

  await productNavigation.getByRole("link", { name: "Sequences", exact: true }).click();
  await expect(page).toHaveURL(/tab=sequences/);
  await page.getByRole("button", { name: "New sequence", exact: true }).click();
  const sequenceDialog = page.getByRole("dialog");
  await sequenceDialog
    .getByLabel("Sequence name", { exact: true })
    .fill("Confirmed welcome series");
  await expect(sequenceDialog.getByLabel("Email template", { exact: true })).toHaveValue(/[0-9a-f-]{36}/);
  await expect(sequenceDialog.getByLabel("Wait days", { exact: true })).toHaveValue("3");
  await sequenceDialog.getByRole("button", { name: "Save sequence as Draft", exact: true }).click();
  await expect(page).toHaveURL(/sequenceId=[0-9a-f-]{36}/);
  await expect(
    page.getByRole("heading", { name: "Confirmed welcome series", exact: true }),
  ).toBeVisible();

  await productNavigation.getByRole("link", { name: "Workflows", exact: true }).click();
  await expect(page).toHaveURL(/tab=workflows/);
  await page.getByRole("button", { name: "Activate workflow", exact: true }).click();
  await expect(page.getByText("Active", { exact: true })).toBeVisible();
  await productNavigation.getByRole("link", { name: "Subscribers", exact: true }).click();
  await page.getByLabel("Email", { exact: true }).fill("sequence-reader@example.test");
  await page.getByLabel("Consent evidence", { exact: true }).fill("Confirmed welcome signup");
  await page.getByLabel("I have permission to send this person newsletters.").check();
  await page.getByRole("button", { name: "Add subscriber", exact: true }).click();
  await expect(page.getByText("sequence-reader@example.test", { exact: true })).toBeVisible();
  await productNavigation.getByRole("link", { name: "Workflows", exact: true }).click();
  await expect(page.getByText("sequence-reader@example.test", { exact: true })).toBeVisible();

  // Step 5: Switch back to the original publication and confirm drafts remain isolated.
  await selector.selectOption(mainPublicationId ?? "");
  await expect(selector).toHaveValue(mainPublicationId);
  await expect(page).toHaveURL(new RegExp(`publicationId=${mainPublicationId}`));
  await productNavigation.getByRole("link", { name: "Drafts", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Drafts", exact: true })).toBeVisible();
  await expect(page.getByText("Signals draft", { exact: true })).toHaveCount(0);
});
