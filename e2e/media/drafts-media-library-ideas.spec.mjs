import { expect, test } from "@playwright/test";
import { enroll } from "../fixtures/pt-hub.mjs";

const base = new URL(process.env.PT_HUB_SMOKE_URL);
test("Social Drafts and Media Library show their own workspace content, and ideas go to the Ideas board", async ({
  page,
}) => {
  test.setTimeout(180_000);
  // Step 1: Enroll a user and seed one idea and one LinkedIn draft via the workspace API.
  await page.setViewportSize({ width: 1280, height: 900 });
  await enroll(page, { name: "Social Views User", email: "social-views@example.test" });
  await page.goto("/");

  const socialHref = await page
    .getByRole("navigation", { name: "Products" })
    .getByRole("link", { name: "Social", exact: true })
    .getAttribute("href");
  const workspaceMatch = /\/w\/([0-9a-f-]{36})\/publishing/.exec(socialHref ?? "");
  expect(workspaceMatch).not.toBeNull();
  const workspace = workspaceMatch?.[1];
  expect(workspace).toBeDefined();
  const csrf = (await page.context().cookies(base.origin)).find(
    (cookie) => cookie.name === "XSRF-TOKEN",
  );
  expect(Boolean(csrf), "browser CSRF cookie").toBe(true);

  const headers = { Accept: "application/json", "X-XSRF-TOKEN": decodeURIComponent(csrf?.value ?? "") };
  for (const [path, data] of [
    ["ideas", { request_key: "social-views-idea", body: "Idea for the Social product" }],
    ["publishing/posts?network=linkedin", { request_key: "social-views-draft", action: "save", body: "Draft for the Social product" }],
  ]) {
    const response = await page.request.post(new URL(`/w/${workspace}/${path}`, base).toString(), { data, headers });
    expect(response.ok(), path).toBe(true);
  }

  // Step 2: Verify Ideas and Drafts views only show their respective workspace items.
  // The old Social ideas view now opens the Ideas board.
  await page.goto(`/w/${workspace}/publishing?view=ideas&network=linkedin`);
  await expect(page).toHaveURL(new RegExp(`/w/${workspace}/ideas$`));
  const productNavigation = page.getByRole("navigation", { name: "Product navigation" });
  await expect(productNavigation.getByRole("link", { name: "Ideas", exact: true })).toHaveAttribute(
    "aria-current",
    "page",
  );
  await expect(page.getByRole("heading", { name: "Ideas", exact: true })).toBeVisible();
  await expect(page.getByRole("button", { name: /Idea for the Social product/ }).first()).toBeVisible();
  await expect(page.getByRole("button", { name: /Draft for the Social product/ })).toHaveCount(0);

  await page.goto(`/w/${workspace}/publishing?view=drafts&network=linkedin`);
  await expect(page).toHaveURL(/view=drafts/);
  await expect(page.getByRole("heading", { name: "Drafts", exact: true })).toBeVisible();
  await expect(page.getByRole("button", { name: /Draft for the Social product/ })).toBeVisible();
  await expect(page.getByRole("button", { name: /Idea for the Social product/ })).toHaveCount(0);

  // Step 3: Upload an image in Media Library, attach it in the composer, and save an idea to the Ideas board.
  await productNavigation.getByRole("link", { name: "Media Library", exact: true }).click();
  await expect(page).toHaveURL(/view=media/);
  await expect(page.getByRole("heading", { name: "Image library", exact: true })).toBeVisible();
  await expect(page.getByRole("button", { name: "Upload image", exact: true })).toBeVisible();
  await page.locator('input[type="file"]').setInputFiles({
    name: "media-library.png",
    mimeType: "image/png",
    buffer: await page.screenshot(),
  });
  await expect(page.getByRole("button", { name: "media-library.png", exact: true })).toBeVisible();
  // A post, even an idea, goes to a connected channel; this journey works on LinkedIn.
  await page.goto(`${new URL(page.url()).pathname}?view=media&network=linkedin`);
  await page.getByRole("button", { name: "Connect simulator", exact: true }).click();
  await expect(page.getByRole("button", { name: "Disconnect", exact: true })).toBeVisible();
  await page.getByRole("button", { name: "New post", exact: true }).click();
  const editor = page.getByRole("dialog");
  await editor.getByLabel("Post text", { exact: true }).fill("Idea created in the editor");
  await editor.getByRole("button", { name: "Add image", exact: true }).click();
  const picker = page.getByRole("dialog", { name: "Add images", exact: true });
  const mediaChoice = picker.getByRole("button", { name: "media-library.png", exact: true });
  await mediaChoice.click();
  await expect(mediaChoice).toHaveAttribute("aria-pressed", "true");
  await picker.getByRole("button", { name: "Add image", exact: true }).click();
  await expect(picker).toHaveCount(0);
  await expect(editor.getByRole("list", { name: "Images" }).locator("img")).toHaveCount(1);
  await editor.getByRole("button", { name: "Save idea", exact: true }).click();
  await expect(page).toHaveURL(new RegExp(`/w/${workspace}/ideas$`));
  await expect(page.getByRole("button", { name: /Idea created in the editor/ }).first()).toBeVisible();

  // Step 4: Configure a posting schedule in Preferences and queue a post into the schedule.
  await page.goto(`/w/${workspace}/publishing?view=drafts&network=linkedin`);
  await productNavigation.getByRole("link", { name: "Preferences", exact: true }).click();
  await expect(page).toHaveURL(/view=preferences/);
  await expect(
    page.getByRole("heading", { name: "Posting schedule · LinkedIn", exact: true }),
  ).toBeVisible();
  await page.getByRole("button", { name: "Add time slot", exact: true }).click();
  await page.getByLabel("Day of week").selectOption("1");
  await page.getByLabel("Local time").fill("23:59");
  await page.getByRole("switch", { name: "Enable posting schedule" }).click();
  await page.getByRole("button", { name: "Save schedule", exact: true }).click();
  await expect(page.getByText("Schedule saved.", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: "New post", exact: true }).click();
  const queuedEditor = page.getByRole("dialog");
  await queuedEditor
    .getByLabel("Post text", { exact: true })
    .fill("Post queued by the configured schedule");
  await queuedEditor.getByRole("button", { name: "Add to queue", exact: true }).click();
  await expect(page).toHaveURL(/view=queue/);
  await expect(
    page.getByRole("button", { name: /Post queued by the configured schedule/ }),
  ).toBeVisible();

  // Step 5: Confirm retired views redirect to Posts and verify Insights and Reports counts.
  await expect(productNavigation.getByRole("link", { name: "Community", exact: true })).toHaveCount(
    0,
  );
  await expect(productNavigation.getByRole("link", { name: "Inbox", exact: true })).toHaveCount(0);

  const publishingUrl = new URL(page.url());
  await page.goto(`${publishingUrl.pathname}?view=community`);
  await expect(page.getByRole("heading", { name: "Posts across all channels" })).toBeVisible();
  await page.goto(`${publishingUrl.pathname}?view=inbox`);
  await expect(page.getByRole("heading", { name: "Posts across all channels" })).toBeVisible();

  await productNavigation.getByRole("link", { name: "Insights", exact: true }).click();
  await expect(page).toHaveURL(/view=insights/);
  await expect(page.getByRole("heading", { name: "Insights", exact: true })).toBeVisible();
  await expect(
    page.locator('[data-slot="insight-metric"]').filter({ hasText: "Posts in queue" }),
  ).toContainText("1");
  await expect(
    page.getByRole("heading", { name: "Engagement data unavailable", exact: true }),
  ).toHaveCount(0);

  await productNavigation.getByRole("link", { name: "Reports", exact: true }).click();
  await expect(page).toHaveURL(/view=reports/);
  await expect(page.getByRole("heading", { name: "Reports", exact: true })).toBeVisible();
  await expect(page.getByRole("row").filter({ hasText: "Scheduled" })).toContainText("1");
});
