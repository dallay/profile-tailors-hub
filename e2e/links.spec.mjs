import { expect, test } from "@playwright/test";
import { enroll } from "./fixtures/pt-hub.mjs";

const base = new URL(process.env.PT_HUB_SMOKE_URL);
const linksBase = new URL(process.env.LINKS_PUBLIC_URL);

test("Links: create collections and shortlinks, normalize slugs, edit, archive, and resolve redirects", async ({
  page,
}) => {
  test.setTimeout(120_000);
  await page.context().addCookies([
    { name: "pt_theme", value: "light", url: base.origin },
    { name: "pt_language", value: "en", url: base.origin },
  ]);
  await page.setViewportSize({ width: 1280, height: 900 });
  await enroll(page, { name: "Links owner", email: "links-owner@example.test" });

  // Open Links and verify the empty state on Short links.
  await page.getByRole("navigation", { name: "Products" }).getByRole("link", { name: "Links", exact: true }).click();
  await expect(page).toHaveURL(/\/w\/[0-9a-f-]{36}\/links$/);
  await expect(page.getByText("No links yet", { exact: true })).toBeVisible();

  // Create a collection first so the new shortlink can be grouped into it.
  const productNavigation = page.getByRole("navigation", { name: "Product navigation" });
  await productNavigation.getByRole("link", { name: "Collections", exact: true }).click();
  await expect(page).toHaveURL(/\/links\?view=collections$/);
  await expect(page.getByText("No collections yet", { exact: true })).toBeVisible();

  await page.getByRole("button", { name: "New collection", exact: true }).click();
  const collectionDialog = page.getByRole("dialog", { name: "New collection" });
  await collectionDialog.getByLabel("Collection name", { exact: true }).fill("Launch campaign");
  await collectionDialog.getByRole("button", { name: "Save collection", exact: true }).click();
  await expect(collectionDialog).toBeHidden();
  const collectionCard = page.locator("article").filter({ hasText: "Launch campaign" });
  await expect(collectionCard).toBeVisible();
  await expect(collectionCard).toContainText("0 links");

  // Create a shortlink, verifying live slug normalization and collection assignment.
  await productNavigation.getByRole("link", { name: "Short links", exact: true }).click();
  await expect(page).toHaveURL(/\/links\?view=short-links$/);
  await page.getByRole("button", { name: "Create link", exact: true }).first().click();
  const createDialog = page.getByRole("dialog", { name: "Create link" });
  await createDialog.getByLabel(/Short name/).fill("  My Launch Link!  ");
  await expect(createDialog.getByText("Short link name: my-launch-link", { exact: true })).toBeVisible();
  await createDialog.getByLabel("Destination URL", { exact: true }).fill("https://example.com/launch");
  await createDialog.getByLabel("Collection", { exact: true }).selectOption({ label: "Launch campaign" });
  await createDialog.getByRole("button", { name: "Save", exact: true }).click();
  await expect(createDialog).toBeHidden();

  const shortUrl = `${linksBase.origin}/my-launch-link`;
  await expect(page.getByRole("link", { name: shortUrl, exact: true })).toBeVisible();
  await expect(page.getByText("https://example.com/launch", { exact: true })).toBeVisible();
  await expect(page.getByText("Collection: Launch campaign", { exact: true })).toBeVisible();
  await expect(page.getByText(/Active/)).toBeVisible();

  // Verify the public redirect service resolves the active shortlink to its destination.
  const initialRedirect = await page.request.get(shortUrl, { maxRedirects: 0 });
  expect([301, 302, 307, 308]).toContain(initialRedirect.status());
  expect(initialRedirect.headers().location).toBe("https://example.com/launch");

  // Edit the shortlink destination (slug remains locked) and verify persistence and updated redirect.
  await page.getByRole("button", { name: "Edit my-launch-link", exact: true }).click();
  const editDialog = page.getByRole("dialog", { name: "Edit link" });
  await expect(editDialog.getByLabel(/Short name/)).toBeDisabled();
  await editDialog.getByLabel("Destination URL", { exact: true }).fill("https://example.com/launch-v2");
  await editDialog.getByRole("button", { name: "Save", exact: true }).click();
  await expect(editDialog).toBeHidden();

  await page.reload();
  await expect(page.getByText("https://example.com/launch-v2", { exact: true })).toBeVisible();
  const updatedRedirect = await page.request.get(shortUrl, { maxRedirects: 0 });
  expect([301, 302, 307, 308]).toContain(updatedRedirect.status());
  expect(updatedRedirect.headers().location).toBe("https://example.com/launch-v2");

  // Archive the shortlink and confirm the public redirect service stops redirecting.
  await page.getByRole("button", { name: "Edit my-launch-link", exact: true }).click();
  const archiveDialog = page.getByRole("dialog", { name: "Edit link" });
  await archiveDialog.getByRole("button", { name: "Archive", exact: true }).click();
  await expect(archiveDialog).toBeHidden();
  await expect(page.getByText(/Archived/)).toBeVisible();

  const archivedResponse = await page.request.get(shortUrl, { maxRedirects: 0 });
  expect([404, 410]).toContain(archivedResponse.status());

  // Delete the collection via its confirmation dialog and verify it is removed.
  await productNavigation.getByRole("link", { name: "Collections", exact: true }).click();
  await expect(collectionCard).toContainText("1 link");
  await collectionCard.getByRole("button", { name: "Delete collection", exact: true }).click();
  const confirmDialog = page.getByRole("alertdialog");
  await expect(confirmDialog).toContainText("Delete collection Launch campaign?");
  await confirmDialog.getByRole("button", { name: "Delete collection", exact: true }).click();
  await expect(confirmDialog).toBeHidden();
  await expect(page.getByText("No collections yet", { exact: true })).toBeVisible();
});
