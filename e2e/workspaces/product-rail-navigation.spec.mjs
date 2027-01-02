import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { enroll } from "../fixtures/pt-hub.mjs";
import { captureVariant } from "../fixtures/social.mjs";

const base = new URL(process.env.PT_HUB_SMOKE_URL);
test("product rail and contextual navigation switch products without changing workspace data", async ({
  page,
}) => {
  test.setTimeout(180_000);
  await page.setViewportSize({ width: 1280, height: 900 });
  await enroll(page, { name: "Sidebar User", email: "sidebar@example.test" });
  await page.goto("/");
  const productRail = page.getByRole("navigation", { name: "Products" });
  const workspaceRail = page.getByRole("navigation", { name: "Workspace settings and workspaces" });
  await expect(page.locator('[data-slot="product-rail"]')).toHaveCSS("width", "64px");
  await expect(page.locator('[data-slot="sidebar"]')).toHaveCSS("width", "224px");
  await expect(productRail.getByRole("link", { name: "Social", exact: true })).toBeVisible();
  await expect(productRail.getByRole("link", { name: "Newsletters", exact: true })).toBeVisible();
  await expect(workspaceRail.getByRole("link", { name: "Settings", exact: true })).toHaveAttribute(
    "href",
    /\/workspaces\/[0-9a-f-]{36}$/,
  );
  await page
    .locator('[data-slot="product-rail"]')
    .getByRole("button", { name: "What’s new", exact: true })
    .click();
  const changelog = page.getByRole("dialog", { name: "What’s new" });
  await expect(changelog.getByRole("listitem").first()).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(changelog).toBeHidden();
  await page.setViewportSize({ width: 320, height: 844 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
  const settingsLink = workspaceRail.getByRole("link", { name: "Settings", exact: true });
  await settingsLink.focus();
  await expect(settingsLink).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/\/workspaces\/[0-9a-f-]{36}$/);
  await page.getByRole("button", { name: "Toggle navigation" }).click();
  await expect(
    page
      .getByRole("navigation", { name: "Product navigation" })
      .getByRole("link", { name: "Workspace settings" }),
  ).toHaveAttribute("aria-current", "page");
  await page.goto("/");
  await page.setViewportSize({ width: 1280, height: 900 });
  if (process.env.SAAS_SCREENSHOT_DIR)
    await page.screenshot({
      path: `${process.env.SAAS_SCREENSHOT_DIR}/shell-home-desktop.png`,
      animations: "disabled",
    });
  await productRail.getByRole("link", { name: "Social", exact: true }).click();
  await expect(page).toHaveURL(/\/w\/[0-9a-f-]{36}\/publishing$/);
  await expect(productRail.getByRole("link", { name: "Social", exact: true })).toHaveAttribute(
    "aria-current",
    "page",
  );
  await expect(
    page.getByRole("heading", { name: "Posts across all channels", exact: true }),
  ).toBeVisible();
  const contextualNavigation = page.getByRole("navigation", { name: "Product navigation" });
  await expect(
    contextualNavigation.getByRole("link", { name: "Calendar", exact: true }),
  ).toBeVisible();
  if (process.env.SAAS_SCREENSHOT_DIR)
    await page.screenshot({
      path: `${process.env.SAAS_SCREENSHOT_DIR}/shell-social-desktop.png`,
      animations: "disabled",
    });
  await contextualNavigation.getByRole("link", { name: "Calendar", exact: true }).click();
  await expect(page).toHaveURL(/\/publishing\?view=week$/);
  await page.getByRole("button", { name: "New post", exact: true }).click();
  await page.getByLabel("Post text").fill("Calendar navigation draft");
  await page.getByRole("button", { name: "Save draft", exact: true }).click();
  await expect(page).toHaveURL(/\/publishing\?view=drafts&network=all$/);
  await expect(
    contextualNavigation.getByRole("link", { name: "Drafts", exact: true }),
  ).toHaveAttribute("aria-current", "page");
  // Threads is not set up on this server, so it is not offered; its posts are still a link away.
  await expect(contextualNavigation.getByRole("button", { name: "Connect Threads", exact: true })).toHaveCount(0);
  const threadsPosts = new URL(page.url());
  threadsPosts.search = "?network=threads";
  await page.goto(threadsPosts.toString());
  await expect(page).toHaveURL(/\/publishing\?network=threads$/);
  await expect(page.getByRole("heading", { name: "Posts on Threads" })).toBeVisible();
  await page.setViewportSize({ width: 390, height: 844 });
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
  if (process.env.SAAS_SCREENSHOT_DIR)
    await page.screenshot({
      path: `${process.env.SAAS_SCREENSHOT_DIR}/shell-mobile.png`,
      animations: "disabled",
    });
  await page.getByRole("button", { name: "Toggle navigation" }).click();
  await expect(
    contextualNavigation.getByRole("link", { name: "Calendar", exact: true }),
  ).toBeVisible();
  if (process.env.SAAS_SCREENSHOT_DIR)
    await page.screenshot({
      path: `${process.env.SAAS_SCREENSHOT_DIR}/shell-mobile-context.png`,
      animations: "disabled",
    });
  await contextualNavigation.getByRole("link", { name: "Posts", exact: true }).click();
  // Section links show every channel, whichever one was open.
  await expect(page).toHaveURL(/\/publishing\?view=list$/);
  await expect(page.getByRole("heading", { name: "Posts across all channels" })).toBeVisible();
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto("/");
  await page.getByRole("button", { name: "Switch workspace" }).click();
  await expect(page.getByRole("menu")).toBeVisible();
  if (process.env.SAAS_SCREENSHOT_DIR)
    await page.screenshot({
      path: process.env.SAAS_SCREENSHOT_DIR + "/after-switcher.png",
      animations: "disabled",
    });
  await expect(page.getByRole("menuitem", { name: "Personal workspace" })).toBeVisible();
  await page.getByRole("menuitem", { name: "Add workspace" }).click();
  const create = page.getByRole("dialog", { name: "Create workspace" });
  await create.getByLabel("New workspace name").fill("Sidebar Studio");
  await create.getByRole("button", { name: "Create workspace" }).click();
  await expect(page.getByRole("heading", { name: "Sidebar Studio" })).toBeVisible();
  await page.getByRole("tab", { name: "Members" }).click();
  await expect(page.getByRole("row").filter({ hasText: "Sidebar User" })).toContainText("owner");
  if (process.env.SAAS_SCREENSHOT_DIR)
    await page.screenshot({
      path: process.env.SAAS_SCREENSHOT_DIR + "/after-settings.png",
      animations: "disabled",
    });
  await page.getByRole("tab", { name: "Danger zone" }).click();
  await page.getByRole("button", { name: "Permanently delete workspace" }).click();
  const confirmation = page.getByRole("alertdialog");
  await expect(confirmation.getByLabel("Password confirmation")).toBeVisible();
  await confirmation.getByRole("button", { name: "Cancel" }).click();
  await expect(page.getByRole("heading", { name: "Sidebar Studio" })).toBeVisible();

  await page.getByRole("button", { name: "Toggle navigation" }).click();
  await expect(page.locator('[data-slot="sidebar"][data-state="collapsed"]')).toBeVisible();
  await page.getByRole("button", { name: "Switch workspace" }).click();
  await Promise.all([
    page.waitForResponse((response) => response.request().method() === "POST" && /\/workspaces\/[0-9a-f-]{36}\/select$/.test(new URL(response.url()).pathname)),
    page.getByRole("menuitem", { name: "Personal workspace" }).click(),
  ]);
  await expect(page).toHaveURL(/\/$/);
  await expect(page.getByRole("heading", { name: "Overview", exact: true })).toBeVisible();
  await expect(page.locator('[data-workspace-tour="workspace"]')).toContainText(
    "Personal workspace",
  );
  await expect(page.getByText("Total Revenue")).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Explore sample dashboard" })).toHaveCount(0);
  if (process.env.SAAS_SCREENSHOT_DIR)
    await page.screenshot({
      path: process.env.SAAS_SCREENSHOT_DIR + "/after-dashboard.png",
      fullPage: true,
      animations: "disabled",
    });
  await page.getByRole("link", { name: "Feedback", exact: true }).click();
  await expect(page.getByText("The Margindrop connection has not been configured.")).toBeVisible();
  await page.route("**/w/*/newsletters**", async (route) => {
    const request = route.request();
    const url = new URL(request.url());
    if (
      request.method() !== "GET" ||
      request.headers()["x-inertia"] !== "true" ||
      !url.pathname.endsWith("/newsletters")
    ) {
      return route.continue();
    }

    const response = await route.fetch();
    const pageData = await response.json();
    const subscribers = pageData.props.subscribers;
    if (url.searchParams.get("subscribers_page") === "2") {
      subscribers.data = [
        {
          id: "01944387-9325-7f07-bbc5-9d8bd4b94962",
          email: "subscriber-page-two@example.test",
          status: "subscribed",
          consent_source: "E2E fixture",
          consented_at: 0,
        },
      ];
      subscribers.previous_page_url = `${url.pathname}?subscribers_page=1&campaigns_page=1&tab=subscribers`;
      subscribers.next_page_url = null;
    } else {
      subscribers.current_page = 1;
      subscribers.next_page_url = `${url.pathname}?subscribers_page=2&campaigns_page=1&tab=subscribers`;
    }
    const headers = response.headers();
    delete headers["content-length"];
    delete headers["content-encoding"];
    await route.fulfill({ status: response.status(), headers, body: JSON.stringify(pageData) });
  });
  await page.getByRole("link", { name: "Newsletters", exact: true }).click();
  const newsletterNavigation = page.getByRole("navigation", { name: "Product navigation" });
  await newsletterNavigation.getByRole("link", { name: "Subscribers", exact: true }).click();
  await page.getByRole("link", { name: "More subscribers" }).click();
  await expect(page.getByText("subscriber-page-two@example.test")).toBeVisible();
  await expect(
    newsletterNavigation.getByRole("link", { name: "Subscribers", exact: true }),
  ).toHaveAttribute("aria-current", "page");
  await expect(page).toHaveURL(/subscribers_page=2.*tab=subscribers/);
  await page.getByRole("link", { name: "Previous subscribers" }).click();
  await expect(page.getByRole("link", { name: "More subscribers" })).toBeVisible();
  await newsletterNavigation.getByRole("link", { name: "Issues", exact: true }).click();
  let releaseCampaignRequest;
  let campaignRequestStarted;
  const campaignRequestStart = new Promise((resolve) => {
    campaignRequestStarted = resolve;
  });
  const campaignRequestGate = new Promise((resolve) => {
    releaseCampaignRequest = resolve;
  });
  await page.route("**/newsletters/campaigns**", async (route) => {
    campaignRequestStarted();
    await campaignRequestGate;
    await route.continue();
  });
  await page.getByLabel("Subject").fill("A new beginning");
  await page.getByLabel("Content").fill("Our first draft.");
  await page.getByRole("button", { name: "Save draft" }).click();
  await campaignRequestStart;
  try {
    await expect(page.getByLabel("Subject")).toBeDisabled();
    await expect(page.getByRole("button", { name: "Save draft", exact: true })).toBeDisabled();
  } finally {
    releaseCampaignRequest();
  }
  await expect(page.getByRole("button", { name: /A new beginning/ })).toBeVisible();
  await expect(page.getByRole("status")).toContainText("Draft saved.");
  await page.unroute("**/newsletters/campaigns**");
  await newsletterNavigation.getByRole("link", { name: "Subscribers", exact: true }).click();
  await page.getByLabel("Email", { exact: true }).fill("newsletter@example.test");
  await page.getByLabel("Consent evidence").fill("Signup form, December 2026");
  await page.getByLabel("I have permission to send this person newsletters.").check();
  let releaseSubscriberRequest;
  let subscriberRequestStarted;
  const subscriberRequestStart = new Promise((resolve) => {
    subscriberRequestStarted = resolve;
  });
  const subscriberRequestGate = new Promise((resolve) => {
    releaseSubscriberRequest = resolve;
  });
  await page.route("**/newsletters/subscribers**", async (route) => {
    subscriberRequestStarted();
    await subscriberRequestGate;
    await route.continue();
  });
  await page.getByRole("button", { name: "Add subscriber" }).click();
  await subscriberRequestStart;
  try {
    await expect(page.getByLabel("Email", { exact: true })).toBeDisabled();
    await expect(page.getByLabel("Consent evidence")).toBeDisabled();
    await expect(
      page.getByLabel("I have permission to send this person newsletters."),
    ).toBeDisabled();
  } finally {
    releaseSubscriberRequest();
  }
  await expect(page.getByText("newsletter@example.test")).toBeVisible();
  await expect(page.getByRole("status")).toContainText("Subscriber added.");
  await page.unroute("**/newsletters/subscribers**");
  await expect(page.getByLabel("Email", { exact: true })).toHaveValue("");
  await page.getByLabel("Email", { exact: true }).fill("newsletter@example.test");
  await page.getByLabel("Consent evidence").fill("Duplicate submission");
  await page.getByLabel("I have permission to send this person newsletters.").check();
  await page.getByRole("button", { name: "Add subscriber" }).click();
  await expect(page.getByRole("alert")).toContainText("Already exists");
  await expect(page.getByLabel("Consent evidence")).toHaveValue("Duplicate submission");
  await expect(page.getByLabel("I have permission to send this person newsletters.")).toBeChecked();
  await page.getByRole("button", { name: "Record unsubscribe" }).click();
  const unsubscribeConfirm = page.getByRole("alertdialog");
  await expect(unsubscribeConfirm).toContainText("newsletter@example.test");
  await unsubscribeConfirm.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(unsubscribeConfirm).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Record unsubscribe" })).toBeVisible();
  await page.getByRole("button", { name: "Record unsubscribe" }).click();
  await expect(unsubscribeConfirm).toBeVisible();
  await unsubscribeConfirm.getByRole("button", { name: "Record unsubscribe", exact: true }).click();
  await expect(page.getByText(/Unsubscribed/)).toBeVisible();
  const newsletterUrl = new URL(page.url());
  const newsletterPath = newsletterUrl.pathname;
  const newsletterPublicationId = newsletterUrl.searchParams.get("publicationId");
  expect(newsletterPublicationId).not.toBeNull();
  await page.goto("/newsletters/subscribe/" + newsletterPath.split("/")[2]);
  await page.getByLabel("Email", { exact: true }).fill("public-news@example.test");
  await page.getByLabel("I agree to receive this newsletter.").check();
  await page.getByRole("button", { name: "Subscribe", exact: true }).click();
  await expect(page.getByRole("status")).toContainText("confirmation email");
  await page.goto(`${newsletterPath}?publicationId=${newsletterPublicationId}&tab=drafts`);
  await page.getByRole("button", { name: /A new beginning/ }).click();
  // Sending starts with the server's review, and nothing goes out without the owner's confirmation.
  await page.getByRole("button", { name: "Review and send" }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Review before sending" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Send now", exact: true })).toBeDisabled();
  await page.goto(`${newsletterPath}?publicationId=${newsletterPublicationId}&tab=drafts`);
  await expect(page.getByRole("button", { name: /A new beginning/ })).toContainText("Draft");

  await page.getByRole("link", { name: "Links", exact: true }).click();
  await page.getByRole("button", { name: "Create link" }).click();
  await page.getByLabel("Short name").fill("  Tésting---__  Línk  ");
  await expect(page.getByText("Short link name: testing-link", { exact: true })).toBeVisible();
  await page.getByLabel("Destination URL").fill("https://example.com/hello");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.getByText("https://example.com/hello")).toBeVisible();
  // The reliability slice's normalization and the brand's contrast roles must both survive the merge.
  for (const [mode, label] of [["light", "Light"], ["dark", "Dark"]]) {
    await page.getByRole("button", { name: "Change theme" }).click();
    await page.getByRole("menuitemradio", { name: label, exact: true }).click();
    if (mode === "dark") await expect(page.locator("html")).toHaveClass(/dark/);
    else await expect(page.locator("html")).not.toHaveClass(/dark/);
    await expect(page.locator('a[href$="/testing-link"]')).toBeVisible();
    const linkContrast = await new AxeBuilder({ page })
      .include('a[href$="/testing-link"]')
      .withRules(["color-contrast"])
      .analyze();
    expect(linkContrast.violations).toEqual([]);
    await page.getByRole("button", { name: "Create link" }).click();
    await page.getByLabel("Short name").fill("Testing Link");
    await page.getByLabel("Destination URL").fill("https://example.com/hello");
    await page.getByRole("button", { name: "Save", exact: true }).click();
    const error = page.getByRole("dialog").getByRole("alert");
    await expect(error).toHaveText("This short name is already in use. Choose another.");
    const errorContrast = await new AxeBuilder({ page })
      .include('[role="dialog"] [role="alert"]')
      .withRules(["color-contrast"])
      .analyze();
    expect(errorContrast.violations).toEqual([]);
    await captureVariant(page, `brand-links-error-${mode}`);
    await page.getByRole("button", { name: "Close" }).click();
  }
  await page.getByRole("button", { name: "Change theme" }).click();
  await page.getByRole("menuitemradio", { name: "Light", exact: true }).click();
  const shortUrl = process.env.LINKS_PUBLIC_URL + "/testing-link";
  const response = await page.request.get(shortUrl, { maxRedirects: 0 });
  expect(response.status(), await response.text()).toBe(302);
  expect(response.headers().location).toBe("https://example.com/hello");
  await page.reload();
  await expect(page.getByText(/1 visit/)).toBeVisible();

  const linksNavigation = page.getByRole("navigation", { name: "Product navigation" });
  await linksNavigation.getByRole("link", { name: "Analytics", exact: true }).click();
  await expect(page).toHaveURL(/view=analytics/);
  await expect(page.getByRole("heading", { name: "Link analytics", exact: true })).toBeVisible();
  await expect(page.getByText("testing-link", { exact: true })).toBeVisible();
  await expect(page.getByText("1 click", { exact: true })).toBeVisible();
  await linksNavigation.getByRole("link", { name: "Short links", exact: true }).click();
  await expect(page).toHaveURL(/view=short-links/);
  await linksNavigation.getByRole("link", { name: "Collections", exact: true }).click();
  await expect(page).toHaveURL(/view=collections/);
  await page.getByRole("button", { name: "New collection", exact: true }).click();
  const collectionDialog = page.getByRole("dialog");
  await collectionDialog.getByLabel("Collection name", { exact: true }).fill("Campaigns");
  await collectionDialog.getByRole("button", { name: "Save collection", exact: true }).click();
  await expect(page.getByText("Campaigns", { exact: true })).toBeVisible();
  await linksNavigation.getByRole("link", { name: "Short links", exact: true }).click();
  await page.getByRole("button", { name: "Edit testing-link" }).click();
  await page
    .getByRole("combobox", { name: "Collection", exact: true })
    .selectOption({ label: "Campaigns" });
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.getByText("Collection: Campaigns", { exact: true })).toBeVisible();
  await linksNavigation.getByRole("link", { name: "Collections", exact: true }).click();
  const campaignCollection = page.locator("article").filter({ hasText: "Campaigns" });
  await expect(campaignCollection).toContainText("1 link");
  await campaignCollection.getByRole("button", { name: "Delete collection", exact: true }).click();
  const deleteCollectionConfirm = page.getByRole("alertdialog");
  await expect(deleteCollectionConfirm).toContainText("Campaigns");
  await deleteCollectionConfirm.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(deleteCollectionConfirm).toHaveCount(0);
  await expect(page.getByText("Campaigns", { exact: true })).toBeVisible();
  await campaignCollection.getByRole("button", { name: "Delete collection", exact: true }).click();
  await expect(deleteCollectionConfirm).toBeVisible();
  await deleteCollectionConfirm.getByRole("button", { name: "Delete collection", exact: true }).click();
  await expect(page.getByText("Campaigns", { exact: true })).toHaveCount(0);

  await linksNavigation.getByRole("link", { name: "Custom domains", exact: true }).click();
  await expect(page).toHaveURL(/view=domains/);
  await page.getByRole("button", { name: "Add domain", exact: true }).click();
  const domainDialog = page.getByRole("dialog");
  await expect(domainDialog).toBeVisible();
  await expect(
    domainDialog.getByRole("heading", { name: "Add custom domain", exact: true }),
  ).toBeVisible();
  await expect(domainDialog).toContainText("Domain name");
  await domainDialog.getByLabel("Domain name", { exact: true }).fill("go.example.test");
  await domainDialog.getByRole("button", { name: "Generate TXT record", exact: true }).click();
  await expect(page.locator("main")).toContainText("go.example.test");
  await expect(
    page.getByText("_profiletailors-verification.go.example.test", { exact: true }),
  ).toBeVisible();
  await expect(page.getByText("profiletailors-link-domain=", { exact: false })).toBeVisible();
  const unverifiedHostResponse = await page.request.get(shortUrl, {
    headers: { host: "go.example.test" },
    maxRedirects: 0,
  });
  expect(unverifiedHostResponse.status()).toBe(404);
  const linkDomainCard = page.locator("article").filter({ hasText: "go.example.test" });
  await linkDomainCard.getByRole("button", { name: "Delete domain", exact: true }).click();
  const deleteDomainConfirm = page.getByRole("alertdialog");
  await expect(deleteDomainConfirm).toContainText("go.example.test");
  await deleteDomainConfirm.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(deleteDomainConfirm).toHaveCount(0);
  await expect(linkDomainCard).toBeVisible();
  await linkDomainCard.getByRole("button", { name: "Delete domain", exact: true }).click();
  await expect(deleteDomainConfirm).toBeVisible();
  await deleteDomainConfirm.getByRole("button", { name: "Delete domain", exact: true }).click();
  await expect(linkDomainCard).toHaveCount(0);
  await linksNavigation.getByRole("link", { name: "Short links", exact: true }).click();
  await expect(page).toHaveURL(/view=short-links/);

  await page.getByRole("button", { name: "Edit testing-link" }).click();
  await page.getByRole("button", { name: "Archive" }).click();
  await expect(page.getByText(/Archived/)).toBeVisible();
  expect((await page.request.get(shortUrl, { maxRedirects: 0 })).status()).toBe(404);
  await linksNavigation.getByRole("link", { name: "Preferences", exact: true }).click();
  await expect(page).toHaveURL(/view=preferences/);
  await expect(page.getByRole("combobox", { name: "Share URL domain" })).toHaveValue("");
  await expect(page.getByRole("option", { name: "go.example.test" })).toHaveCount(0);
  await page.goto("/");

  const personalSocialLink = page.getByRole("link", { name: "Social", exact: true });
  const personalPublishingPath = await personalSocialLink.getAttribute("href");
  expect(personalPublishingPath).toMatch(/^\/w\/[0-9a-f-]{36}\/publishing$/);
  await expect(page.getByRole("link", { name: "Create social post" })).toHaveAttribute(
    "href",
    personalPublishingPath,
  );
  await personalSocialLink.focus();
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(new URL(personalPublishingPath, base).href);
  await expect(page.getByRole("heading", { name: "Posts across all channels" })).toBeVisible();
  await expect(page.getByRole("link", { name: "Social", exact: true })).toHaveAttribute(
    "aria-current",
    "page",
  );
  await expect(
    contextualNavigation.getByRole("button", { name: "Connect LinkedIn", exact: true }),
  ).toBeVisible();
  await expect(page.getByRole("button", { name: "Ideas", exact: true })).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Media", exact: true })).toHaveCount(0);
  await page.reload();
  await expect(page.getByRole("heading", { name: "Posts across all channels" })).toBeVisible();
  await page.goBack();
  await expect(page).toHaveURL(base.origin + "/");
  await page.goto(personalPublishingPath);
  await expect(page.getByRole("heading", { name: "Posts across all channels" })).toBeVisible();
  await page.goBack();
  await expect(page).toHaveURL(base.origin + "/");

  await page.setViewportSize({ width: 390, height: 844 });
  await page.getByRole("button", { name: "Toggle navigation" }).click();
  const mobileSidebar = page.getByRole("dialog", { name: "Sidebar" });
  await mobileSidebar.getByRole("button", { name: "Switch workspace" }).click();
  await expect(page.getByRole("menu")).toHaveAttribute("data-side", "bottom");
  await page.getByRole("menuitem", { name: "Sidebar Studio" }).click();
  await expect(page.getByRole("heading", { name: "Overview", exact: true })).toBeVisible();
  await expect(page.locator('[data-workspace-tour="workspace"]')).toContainText("Sidebar Studio");
  await expect(mobileSidebar).toHaveCount(0);
  const studioSocialLink = page
    .getByRole("navigation", { name: "Products" })
    .getByRole("link", { name: "Social", exact: true });
  const studioPublishingPath = await studioSocialLink.getAttribute("href");
  expect(studioPublishingPath).toMatch(/^\/w\/[0-9a-f-]{36}\/publishing$/);
  expect(studioPublishingPath).not.toBe(personalPublishingPath);
  await studioSocialLink.click();
  await expect(page).toHaveURL(new URL(studioPublishingPath, base).href);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
  await page.goto("/workspaces");
  await page.setViewportSize({ width: 1280, height: 900 });

  await page.getByRole("button", { name: "Language: EN", exact: true }).press("Enter");
  const spanish = page.getByRole("menuitemradio", { name: "Español ES", exact: true });
  await expect(spanish).toBeVisible();
  await page.keyboard.press("End");
  await expect(spanish).toBeFocused();
  await page.keyboard.press("Enter");

  await expect(page.locator("html")).toHaveAttribute("lang", "es");
  await expect(page.getByRole("heading", { name: "Espacios de trabajo" })).toBeVisible();
  await page.getByRole("button", { name: "Cambiar tema" }).click();
  await page.getByRole("menuitemradio", { name: "Oscuro" }).click();
  await expect(page.locator("html")).toHaveClass(/dark/);

  const palette = await page
    .getByRole("button", { name: "Nuevo espacio de trabajo" })
    .evaluate((element) => {
      // Computed CSS colors may be RGB, OKLCH or another supported color space.
      // Rasterize each opaque color into a single sRGB pixel before applying WCAG luminance.
      const canvas = document.createElement("canvas");
      canvas.width = canvas.height = 1;
      const context = canvas.getContext("2d", { colorSpace: "srgb", willReadFrequently: true });
      if (!context) throw new Error("Could not create an sRGB canvas for contrast verification.");
      const rgb = (value) => {
        if (!CSS.supports("color", value)) throw new Error("Unsupported computed color: " + value);
        context.clearRect(0, 0, 1, 1);
        context.fillStyle = value;
        context.fillRect(0, 0, 1, 1);
        const [red, green, blue, alpha] = context.getImageData(0, 0, 1, 1).data;
        if (alpha !== 255) throw new Error("Expected an opaque color: " + value);
        return [red, green, blue];
      };
      const luminance = (value) => {
        const channels = rgb(value).map((channel) => {
          const normalized = channel / 255;
          return normalized <= 0.04045 ? normalized / 12.92 : ((normalized + 0.055) / 1.055) ** 2.4;
        });
        return channels[0] * 0.2126 + channels[1] * 0.7152 + channels[2] * 0.0722;
      };
      const style = getComputedStyle(element);
      const colors = [luminance(style.backgroundColor), luminance(style.color)].sort(
        (a, b) => b - a,
      );
      return {
        contrast: (colors[0] + 0.05) / (colors[1] + 0.05),
        foreground: style.color,
        background: style.backgroundColor,
      };
    });
  expect(palette.contrast, JSON.stringify(palette)).toBeGreaterThanOrEqual(4.5);

  await page.reload();
  await expect(page.locator("html")).toHaveAttribute("lang", "es");
  await expect(page.locator("html")).toHaveClass(/dark/);
  await expect(page.getByRole("heading", { name: "Espacios de trabajo" })).toBeVisible();
});
