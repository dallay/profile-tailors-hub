import { expect, test } from "@playwright/test";
import { newsletterWorkspace } from "../fixtures/newsletters.mjs";
import { captureVariant } from "../fixtures/social.mjs";
test("Newsletters keep an open draft edit across tabs and save it to the same draft", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  const workspace = await newsletterWorkspace(page, {
    name: "Newsletter Draft Identity User",
    email: "newsletter-draft-identity@example.test",
  });
  const navigation = page.getByRole("navigation", { name: "Product navigation" });
  await page.goto(`/w/${workspace}/newsletters?tab=drafts`);
  await page.getByLabel("Subject", { exact: true }).fill("Original synthetic draft");
  await page.getByLabel("Content", { exact: true }).fill("Synthetic body that stays the same.");
  await page.getByRole("button", { name: "Save draft", exact: true }).click();
  const drafts = page.getByRole("button", { name: /synthetic draft/ });
  await expect(drafts).toHaveCount(1);

  await drafts.click();
  await expect(page.getByRole("heading", { name: "Edit issue", exact: true })).toBeVisible();
  await page.getByLabel("Subject", { exact: true }).fill("Edited synthetic draft");
  await navigation.getByRole("link", { name: "Subscribers", exact: true }).click();
  await expect(page).toHaveURL(/tab=subscribers/);
  await navigation.getByRole("link", { name: "Drafts", exact: true }).click();
  await expect(page).toHaveURL(/tab=drafts/);
  await captureVariant(page, "newsletters-draft-identity-returned");

  // Soft checks keep the run going so the evidence shows both the editor and the saved list.
  await expect.soft(page.getByRole("heading", { name: "Edit issue", exact: true })).toBeVisible();
  await expect.soft(page.getByLabel("Subject", { exact: true })).toHaveValue("Edited synthetic draft");
  await page.getByRole("button", { name: "Save draft", exact: true }).click();
  await expect(page.getByRole("status")).toContainText("Draft saved.");
  await captureVariant(page, "newsletters-draft-identity-saved");
  await expect(drafts).toHaveCount(1);
  await expect(page.getByRole("button", { name: /Edited synthetic draft/ })).toBeVisible();
  await expect(page.getByRole("button", { name: /Original synthetic draft/ })).toHaveCount(0);

  // Using a template starts a new draft; it never inherits the draft being edited.
  await page.getByRole("button", { name: /Edited synthetic draft/ }).click();
  await expect(page.getByRole("heading", { name: "Edit issue", exact: true })).toBeVisible();
  await navigation.getByRole("link", { name: "Templates", exact: true }).click();
  await page.getByRole("button", { name: "New template", exact: true }).click();
  const templateDialog = page.getByRole("dialog");
  await templateDialog.getByLabel("Template name", { exact: true }).fill("Synthetic template");
  await templateDialog.getByLabel("Subject", { exact: true }).fill("From the synthetic template");
  await templateDialog.getByLabel("Content", { exact: true }).fill("Template body.");
  await templateDialog.getByRole("button", { name: "Save template", exact: true }).click();
  await expect(page.getByRole("button", { name: "Use template", exact: true })).toBeVisible();
  await navigation.getByRole("link", { name: "Drafts", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Edit issue", exact: true })).toBeVisible();
  await page.getByLabel("Content", { exact: true }).fill("An unsaved change to the edited draft.");
  await navigation.getByRole("link", { name: "Templates", exact: true }).click();

  // Unsaved changes are only replaced after the person confirms it in ConfirmActionDialog.
  await page.getByRole("button", { name: "Use template", exact: true }).click();
  const useTemplateConfirm = page.getByRole("alertdialog");
  await expect(useTemplateConfirm).toBeVisible();
  await useTemplateConfirm.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(useTemplateConfirm).toHaveCount(0);
  await expect(page).toHaveURL(/tab=templates/);
  await page.getByRole("button", { name: "Use template", exact: true }).click();
  await expect(useTemplateConfirm).toBeVisible();
  await useTemplateConfirm.getByRole("button", { name: "Discard and use template", exact: true }).click();
  await expect(page).toHaveURL(/tab=drafts/);
  await expect(page.getByRole("heading", { name: "New draft", exact: true })).toBeVisible();
  await expect(page.getByLabel("Subject", { exact: true })).toHaveValue("From the synthetic template");
  await page.getByRole("button", { name: "Save draft", exact: true }).click();
  await expect(page.getByRole("button", { name: /From the synthetic template/ })).toBeVisible();
  await expect(page.getByRole("button", { name: /Edited synthetic draft/ })).toBeVisible();

  // Deleting a saved template requires confirmation via ConfirmActionDialog.
  await navigation.getByRole("link", { name: "Templates", exact: true }).click();
  await expect(page).toHaveURL(/tab=templates/);
  const syntheticTemplateCard = page.locator("article").filter({ hasText: "Synthetic template" });
  await syntheticTemplateCard.getByRole("button", { name: "Delete", exact: true }).click();
  const deleteTemplateConfirm = page.getByRole("alertdialog");
  await expect(deleteTemplateConfirm).toContainText("Synthetic template");
  await deleteTemplateConfirm.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(deleteTemplateConfirm).toHaveCount(0);
  await expect(syntheticTemplateCard).toBeVisible();
  await syntheticTemplateCard.getByRole("button", { name: "Delete", exact: true }).click();
  await expect(deleteTemplateConfirm).toBeVisible();
  await deleteTemplateConfirm.getByRole("button", { name: "Delete template", exact: true }).click();
  await expect(syntheticTemplateCard).toHaveCount(0);
});
