import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { startSocial } from "../fixtures/social.mjs";
test("Social composer writes once, then customizes each network against its own limits", async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1280, height: 900 });
  const { workspace } = await startSocial(page, { name: "Social Customize User", email: "social-customize@example.test" });
  await page.goto(`/w/${workspace}/publishing?network=linkedin`);
  await page.getByRole("button", { name: "Connect simulator", exact: true }).click();
  await expect(page.getByRole("button", { name: "Disconnect", exact: true })).toBeVisible();

  // Both channels are selected for a new post across all channels; Step 1 surfaces per-channel limits inline while keeping Save draft enabled.
  await page.goto(`/w/${workspace}/publishing?network=all`);
  await page.getByRole("button", { name: "New post", exact: true }).first().click();
  const composer = page.getByRole("dialog");
  const shared = "L".repeat(600);
  const sharedText = composer.getByLabel("Post text", { exact: true });
  await sharedText.fill(shared);
  await expect(composer.locator("#post-text-count")).toContainText("600 / 3000");
  await expect(composer.locator("#post-text-count")).toContainText("100 characters over the Threads limit");
  await expect(sharedText).toHaveAttribute("aria-invalid", "true");
  await expect(composer.getByRole("button", { name: "Copy per channel" })).toHaveCount(0);
  const threadsPreview = composer.getByRole("region", { name: "Preview on Threads" });
  await expect(threadsPreview).toContainText("100 characters over the Threads limit");
  await expect(composer.getByRole("region", { name: "Preview on LinkedIn" })).toContainText(shared.slice(0, 50));
  await expect(composer.getByRole("button", { name: "Save draft", exact: true })).toBeEnabled();

  // Each network gets its own editor and counter; fixing Threads leaves LinkedIn's text alone.
  await composer.getByRole("button", { name: "Customize for each network" }).click();
  const linkedinText = composer.getByLabel("LinkedIn post text", { exact: true });
  const threadsText = composer.getByLabel("Threads post text", { exact: true });
  await expect(linkedinText).toHaveValue(shared);
  await expect(composer.locator("#post-text-count-linkedin")).toHaveText(/^600 \/ 3000\s*$/);
  // One network is open at a time; the others fold to a line until opened.
  await expect(threadsText).toHaveCount(0);
  await composer.getByRole("button", { name: /^Edit the Threads post/ }).click();
  await expect(composer.locator("#post-text-count-threads")).toContainText("100 characters over the Threads limit");
  await threadsText.fill("A short take for Threads");
  await expect(composer.locator("#post-text-count-threads")).toHaveText(/^24 \/ 500\s*$/);
  await expect(composer.getByText("Customized", { exact: true })).toHaveCount(1);
  await expect(threadsPreview).toContainText("A short take for Threads");
  await expect(threadsPreview).not.toContainText("over the Threads limit");
  // Save draft and the delivery button turn enabled now; let every fade finish before checking contrast.
  const saveDraft = composer.getByRole("button", { name: "Save draft", exact: true });
  await expect(saveDraft).toBeEnabled();
  await expect(saveDraft).toHaveCSS("opacity", "1");
  await composer.evaluate((dialog) =>
    Promise.allSettled(dialog.getAnimations({ subtree: true }).map((animation) => animation.finished)),
  );
  expect((await new AxeBuilder({ page }).include('[role="dialog"]').analyze()).violations).toEqual([]);

  // Going back keeps each network's copy; resetting Threads makes it follow the shared post again.
  await composer.getByRole("button", { name: "Back", exact: true }).click();
  await expect(threadsPreview).toContainText("A short take for Threads");
  await composer.getByRole("button", { name: "Customize for each network" }).click();
  await composer.getByRole("button", { name: "Use the shared post" }).click();
  await expect(threadsText).toHaveValue(shared);
  await threadsText.fill("A short take for Threads");

  await saveDraft.click();
  await expect(page).toHaveURL(/view=drafts/);
  // Two drafts, one per network, each with its own text.
  await expect(page.getByRole("button", { name: /^A short take for Threads/ })).toHaveCount(1);
  await expect(page.getByRole("button", { name: new RegExp(`^${shared.slice(0, 40)}`) })).toHaveCount(1);
});
