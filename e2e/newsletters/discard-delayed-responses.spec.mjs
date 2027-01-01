import { expect, test } from "@playwright/test";
import { newsletterWorkspace } from "../fixtures/newsletters.mjs";
test("Newsletters discard delayed template and campaign body responses after navigation or history changes", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  const workspace = await newsletterWorkspace(page, {
    name: "Newsletter Delayed Response User",
    email: "newsletter-delayed-response@example.test",
  });
  const products = page.getByRole("navigation", { name: "Products" });
  const navigation = page.getByRole("navigation", { name: "Product navigation" });
  const selector = page.getByRole("combobox", { name: "Publication" });

  // Seed one template and one draft in the main publication, plus a second publication.
  await page.goto(`/w/${workspace}/newsletters?tab=templates`);
  const mainPublication = await selector.inputValue();
  await page.getByRole("button", { name: "New template", exact: true }).click();
  const templateDialog = page.getByRole("dialog");
  await templateDialog.getByLabel("Template name", { exact: true }).fill("Delayed template");
  await templateDialog.getByLabel("Subject", { exact: true }).fill("Delayed template subject");
  await templateDialog.getByLabel("Content", { exact: true }).fill("Delayed template full body.");
  await templateDialog.getByRole("button", { name: "Save template", exact: true }).click();
  await expect(page.getByRole("button", { name: "Use template", exact: true })).toBeVisible();

  await navigation.getByRole("link", { name: "Drafts", exact: true }).click();
  await expect(page).toHaveURL(/tab=drafts/);
  await page.getByLabel("Subject", { exact: true }).fill("Delayed draft");
  await page.getByLabel("Content", { exact: true }).fill("Delayed draft full body.");
  await page.getByRole("button", { name: "Save draft", exact: true }).click();
  await expect(page.getByRole("button", { name: /Delayed draft/ })).toBeVisible();

  await page.getByRole("button", { name: "New publication", exact: true }).click();
  await page.getByRole("dialog").getByLabel("Publication name", { exact: true }).fill("Second race publication");
  await page.getByRole("dialog").getByRole("button", { name: "Create publication", exact: true }).click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  const secondPublication = await selector.inputValue();
  expect(secondPublication).not.toBe(mainPublication);

  // 1. Hold GET /templates/{id}, leave Newsletters via Products sidebar to Links, then release.
  await page.goto(`/w/${workspace}/newsletters?publicationId=${mainPublication}&tab=templates`);
  let templateInFlight;
  let templateSettled;
  let releaseTemplate;
  const resetTemplateGate = () => {
    let markInFlight;
    let markSettled;
    templateInFlight = new Promise((resolve) => {
      markInFlight = resolve;
    });
    templateSettled = new Promise((resolve) => {
      markSettled = resolve;
    });
    const gate = new Promise((resolve) => {
      releaseTemplate = resolve;
    });
    return { markInFlight, markSettled, gate };
  };
  let templateGate = resetTemplateGate();
  const templatePattern = new RegExp(`/w/${workspace}/newsletters/templates/[0-9a-f-]{36}(\\?|$)`);
  await page.route(templatePattern, async (route) => {
    const current = templateGate;
    const response = await route.fetch();
    current.markInFlight();
    await current.gate;
    try {
      await route.fulfill({ response });
    } catch {
      // Request may already be aborted by navigation; settling the gate is still what we await.
    } finally {
      current.markSettled();
    }
  });

  await page.getByRole("button", { name: "Use template", exact: true }).click();
  await templateInFlight;
  await products.getByRole("link", { name: "Links", exact: true }).click();
  await expect(page).toHaveURL(new RegExp(`/w/${workspace}/links`));
  releaseTemplate();
  await templateSettled;
  await page.evaluate(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  await expect(page).toHaveURL(new RegExp(`/w/${workspace}/links`));

  // Returning to Newsletters -> Drafts must not show the discarded template draft.
  await page.goto(`/w/${workspace}/newsletters?publicationId=${mainPublication}&tab=drafts`);
  await expect(page.getByRole("heading", { name: "New draft", exact: true })).toBeVisible();
  await expect(page.getByLabel("Subject", { exact: true })).toHaveValue("");
  await expect(page.getByLabel("Content", { exact: true })).toHaveValue("");

  // 2. Hold GET /templates/{id}, switch newsletter tab via sidebar to Subscribers, then release.
  await navigation.getByRole("link", { name: "Templates", exact: true }).click();
  await expect(page).toHaveURL(/tab=templates/);
  templateGate = resetTemplateGate();
  await page.getByRole("button", { name: "Use template", exact: true }).click();
  await templateInFlight;
  await navigation.getByRole("link", { name: "Subscribers", exact: true }).click();
  await expect(page).toHaveURL(/tab=subscribers/);
  releaseTemplate();
  await templateSettled;
  await page.evaluate(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  await expect(page).toHaveURL(/tab=subscribers/);
  await expect(page.getByRole("alert")).toHaveCount(0);

  await navigation.getByRole("link", { name: "Drafts", exact: true }).click();
  await expect(page).toHaveURL(/tab=drafts/);
  await expect(page.getByRole("heading", { name: "New draft", exact: true })).toBeVisible();
  await expect(page.getByLabel("Subject", { exact: true })).toHaveValue("");
  await expect(page.getByLabel("Content", { exact: true })).toHaveValue("");
  await page.unroute(templatePattern);

  // 3. Hold GET /campaigns/{id}/content, navigate via browser history to another publication, then release.
  await page.goto(`/w/${workspace}/newsletters?publicationId=${secondPublication}&tab=drafts`);
  await selector.selectOption(mainPublication);
  await expect(page).toHaveURL(new RegExp(`publicationId=${mainPublication}.*tab=drafts`));
  await expect(page.getByRole("button", { name: /Delayed draft/ })).toBeVisible();

  let markCampaignInFlight;
  const campaignInFlight = new Promise((resolve) => {
    markCampaignInFlight = resolve;
  });
  let markCampaignSettled;
  const campaignSettled = new Promise((resolve) => {
    markCampaignSettled = resolve;
  });
  let releaseCampaign;
  const campaignGate = new Promise((resolve) => {
    releaseCampaign = resolve;
  });
  const campaignPattern = new RegExp(`/w/${workspace}/newsletters/campaigns/[0-9a-f-]{36}/content(\\?|$)`);
  await page.route(campaignPattern, async (route) => {
    const response = await route.fetch();
    markCampaignInFlight();
    await campaignGate;
    try {
      await route.fulfill({ response });
    } catch {
      // Request may already be aborted by history navigation; settling the gate is still what we await.
    } finally {
      markCampaignSettled();
    }
  });

  await page.getByRole("button", { name: /Delayed draft/ }).click();
  await campaignInFlight;
  await page.goBack();
  await expect(page).toHaveURL(new RegExp(`publicationId=${secondPublication}.*tab=drafts`));
  releaseCampaign();
  await campaignSettled;
  await page.evaluate(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  await expect(page).toHaveURL(new RegExp(`publicationId=${secondPublication}.*tab=drafts`));
  await expect(page.getByRole("heading", { name: "New draft", exact: true })).toBeVisible();
  await expect(page.getByLabel("Subject", { exact: true })).toHaveValue("");
  await expect(page.getByLabel("Content", { exact: true })).toHaveValue("");
  await expect(page.getByRole("alert")).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Save draft", exact: true })).toBeEnabled();
  await page.unroute(campaignPattern);
});
