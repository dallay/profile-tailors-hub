import { expect, test } from "@playwright/test";
import { newsletterWorkspace } from "../fixtures/newsletters.mjs";
import { captureVariant } from "../fixtures/social.mjs";
test("Newsletters never carry unsaved edits, consent or errors into another publication", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  const workspace = await newsletterWorkspace(page, {
    name: "Newsletter Publication Isolation User",
    email: "newsletter-publication-isolation@example.test",
  });
  const navigation = page.getByRole("navigation", { name: "Product navigation" });
  const selector = page.getByRole("combobox", { name: "Publication" });
  await page.goto(`/w/${workspace}/newsletters?tab=drafts`);
  const mainPublication = await selector.inputValue();
  await page.getByRole("button", { name: "New publication", exact: true }).click();
  await page.getByRole("dialog").getByLabel("Publication name", { exact: true }).fill("Second synthetic publication");
  await page.getByRole("dialog").getByRole("button", { name: "Create publication", exact: true }).click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  const secondPublication = await selector.inputValue();
  expect(secondPublication).not.toBe(mainPublication);

  await selector.selectOption(mainPublication);
  await expect(page).toHaveURL(new RegExp(`publicationId=${mainPublication}`));
  await navigation.getByRole("link", { name: "Subscribers", exact: true }).click();
  for (const attempt of [1, 2]) {
    await page.getByLabel("Email", { exact: true }).fill("isolation@example.test");
    await page.getByLabel("Consent evidence", { exact: true }).fill(`Synthetic consent ${attempt}`);
    await page.getByLabel("I have permission to send this person newsletters.").check();
    await page.getByRole("button", { name: "Add subscriber", exact: true }).click();
  }
  await expect(page.getByRole("alert")).toContainText("Already exists");
  await expect(page.getByLabel("Consent evidence", { exact: true })).toHaveValue("Synthetic consent 2");

  await navigation.getByRole("link", { name: "Drafts", exact: true }).click();
  await page.getByLabel("Subject", { exact: true }).fill("Main publication draft");
  await page.getByLabel("Content", { exact: true }).fill("Only for the main publication.");
  await page.getByRole("button", { name: "Save draft", exact: true }).click();
  await page.getByRole("button", { name: /Main publication draft/ }).click();
  await page.getByLabel("Subject", { exact: true }).fill("Unsaved main edit");

  await selector.selectOption(secondPublication);
  await expect(page).toHaveURL(new RegExp(`publicationId=${secondPublication}`));
  await captureVariant(page, "newsletters-publication-isolation-switched");
  await expect.soft(page.getByRole("heading", { name: "New draft", exact: true })).toBeVisible();
  await expect.soft(page.getByLabel("Subject", { exact: true })).toHaveValue("");
  await expect.soft(page.getByLabel("Content", { exact: true })).toHaveValue("");
  await expect.soft(page.getByRole("alert")).toHaveCount(0);
  await navigation.getByRole("link", { name: "Subscribers", exact: true }).click();
  await expect.soft(page.getByLabel("Email", { exact: true })).toHaveValue("");
  await expect.soft(page.getByLabel("Consent evidence", { exact: true })).toHaveValue("");
  await expect.soft(page.getByLabel("I have permission to send this person newsletters.")).not.toBeChecked();

  // Saving in the second publication creates its own draft and leaves the main one untouched.
  await navigation.getByRole("link", { name: "Drafts", exact: true }).click();
  await page.getByLabel("Subject", { exact: true }).fill("Second publication draft");
  await page.getByLabel("Content", { exact: true }).fill("Only for the second publication.");
  await page.getByRole("button", { name: "Save draft", exact: true }).click();
  await expect(page.getByRole("button", { name: /Second publication draft/ })).toBeVisible();
  await expect(page.getByRole("button", { name: /Main publication draft|Unsaved main edit/ })).toHaveCount(0);

  for (const step of ["back", "forward"]) {
    if (step === "back") await page.goBack();
    else await page.goForward();
    await expect(page.getByRole("alert")).toHaveCount(0);
    await expect(page.getByRole("heading", { name: "Edit issue", exact: true })).toHaveCount(0);
    const subject = page.getByLabel("Subject", { exact: true });
    if (await subject.count()) await expect(subject).not.toHaveValue(/Unsaved main edit|Main publication draft/);
    const consent = page.getByLabel("Consent evidence", { exact: true });
    if (await consent.count()) await expect(consent).not.toHaveValue(/Synthetic consent/);
  }
  await selector.selectOption(mainPublication);
  // The sidebar links follow the active publication, so wait for the switch before using them.
  await expect(page).toHaveURL(new RegExp(`publicationId=${mainPublication}`));
  await navigation.getByRole("link", { name: "Drafts", exact: true }).click();
  await expect(page).toHaveURL(new RegExp(`publicationId=${mainPublication}.*tab=drafts`));
  await expect(page.getByRole("button", { name: /Main publication draft/ })).toBeVisible();
  await expect(page.getByRole("button", { name: /Second publication draft|Unsaved main edit/ })).toHaveCount(0);
});
