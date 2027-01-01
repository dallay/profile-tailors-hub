import { expect, test } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";
import { enroll, sql } from "./fixtures/pt-hub.mjs";

const base = new URL(process.env.PT_HUB_SMOKE_URL);

// Runs only via `pnpm test:e2e:social-wiremock` (the other suites expect
// the simulated drivers): the Hub then talks to the local WireMock
// container for LinkedIn and Threads, so connecting, publishing and the requests each network received
// can be checked end to end without a real account.
const wiremock = process.env.SAAS_SMOKE_WIREMOCK_URL ?? "http://localhost:8089";
if (process.env.SAAS_SMOKE_SOCIAL !== "wiremock") {
  throw new Error(
    "e2e/social-wiremock.spec.mjs requires SAAS_SMOKE_SOCIAL=wiremock and the WireMock container. Run `pnpm test:e2e:social-wiremock`.",
  );
}

const shots = process.env.SAAS_SCREENSHOT_DIR;
async function waitForSettledAnimations(page) {
  await page.waitForFunction(() => document.getAnimations().every((animation) => animation.playState !== "running"));
}

async function shot(page, name, options = {}) {
  if (!shots) return;
  await page.mouse.move(0, 0);
  await page.screenshot({ path: `${shots}/social-wiremock-${name}.png`, animations: "disabled", ...options });
}

/** Form bodies arrive URL-encoded; uploads are binary and stay as they are. */
function decoded(value) {
  try {
    return decodeURIComponent(value.replace(/\+/g, " "));
  } catch {
    return value;
  }
}

/** The requests WireMock received since `since`, as method, path and decoded body. */
async function received(since) {
  const journal = await (await fetch(`${wiremock}/__admin/requests`)).json();
  return journal.requests
    .filter((entry) => entry.request.loggedDate >= since - 1000)
    .map(({ request }) => ({
      method: request.method,
      url: decoded(request.url),
      body: decoded(request.body ?? ""),
    }));
}

async function deliveredText(since, network, text) {
  const path = network === "linkedin" ? /^\/rest\/posts$/ : /^\/v1\.0\/[^/]+\/threads$/;
  return (await received(since)).some(
    (request) => request.method === "POST" && path.test(request.url.split("?")[0]) && `${request.url} ${request.body}`.includes(text),
  );
}

async function openComposer(page, workspace, network) {
  await page.goto(`/w/${workspace}/publishing?network=${network}`);
  await page.getByRole("button", { name: "New post", exact: true }).first().click();
  return page.getByRole("dialog");
}

async function chooseScheduleMode(composer, label) {
  await composer.getByRole("button", { name: /, choose when to publish$/ }).click();
  const option = composer.page().getByRole("menuitemradio", { name: label, exact: true });
  const more = composer.page().getByRole("button", { name: "More posting actions" });
  await expect(option.or(more)).toBeVisible();
  if (!(await option.isVisible())) await more.click();
  await option.click();
}

test("Social publishes to one and to two networks through WireMock, scheduled, queued and right away", async ({ page }) => {
  test.setTimeout(240_000);
  expect((await fetch(`${wiremock}/__admin/health`)).ok, "WireMock is running").toBe(true);
  await page.setViewportSize({ width: 1440, height: 960 });
  await page.context().addCookies([{ name: "pt_language", value: "en", url: base.origin }]);
  await enroll(page, { name: "Social WireMock User", email: "social-wiremock@example.test" });
  const socialHref = await page
    .getByRole("navigation", { name: "Products" })
    .getByRole("link", { name: "Social", exact: true })
    .getAttribute("href");
  const workspace = /\/w\/([0-9a-f-]{36})\/publishing/.exec(socialHref ?? "")?.[1];
  expect(workspace).toBeDefined();
  const sidebar = page.getByRole("navigation", { name: "Product navigation" });

  // Nothing is connected: the calendar is closed and the sidebar offers both networks.
  await page.goto(`/w/${workspace}/publishing?view=week&network=all`);
  await expect(page.getByText("Connect a channel to plan posts on the calendar.")).toBeVisible();
  await expect(sidebar.getByRole("button", { name: "Connect LinkedIn", exact: true })).toBeVisible();
  await expect(sidebar.getByRole("button", { name: "Connect Threads", exact: true })).toBeVisible();
  await shot(page, "01-nothing-connected");

  // Connecting goes through WireMock's OAuth screens and comes back with each profile.
  for (const network of ["LinkedIn", "Threads"]) {
    await sidebar.getByRole("button", { name: `Connect ${network}`, exact: true }).click();
    await expect(sidebar.getByRole("link", { name: new RegExp(`\\(${network}\\)$`) })).toBeVisible();
  }
  await page.goto(`/w/${workspace}/publishing?view=channels&network=all`);
  const settings = page.locator('[aria-labelledby="channel-settings-title"]');
  await expect(settings).toContainText("2 channels connected");
  await expect(sidebar.getByRole("button", { name: /^Connect / })).toHaveCount(0);
  // Each WireMock profile carries an inline picture, so every connected channel shows a loaded avatar.
  const avatars = sidebar.locator('img[src^="data:image/svg+xml"]');
  await expect(avatars).toHaveCount(2);
  await expect.poll(() => avatars.evaluateAll((images) => images.every((image) => image.naturalWidth > 0))).toBe(true);
  await shot(page, "02-channels-connected");

  // Preferences list the same accounts, each with its picture, in one column of settings sections.
  await page.goto(`/w/${workspace}/publishing?view=preferences&network=linkedin`);
  const accounts = page.locator('[aria-labelledby="account-sharing-title"]');
  const accountAvatars = accounts.locator('img[src^="data:image/svg+xml"]');
  await expect(accountAvatars).toHaveCount(2);
  await expect.poll(() => accountAvatars.evaluateAll((images) => images.every((image) => image.naturalWidth > 0))).toBe(true);
  await page.getByRole("button", { name: "Add time slot", exact: true }).click();
  await page.getByRole("button", { name: "Add time slot", exact: true }).click();
  expect((await new AxeBuilder({ page }).include("main").analyze()).violations).toEqual([]);
  await shot(page, "02b-preferences", { fullPage: true });
  await page.emulateMedia({ colorScheme: "dark" });
  await shot(page, "02c-preferences-dark", { fullPage: true });
  await page.emulateMedia({ colorScheme: "light" });

  // Sharing LinkedIn keeps the channel connected: its posts now go out through the shared account.
  const ownAccounts = page.getByRole("list", { name: "Your accounts", exact: true });
  await ownAccounts
    .getByRole("listitem")
    .filter({ hasText: "WireMock Dev User" })
    .getByRole("button", { name: "Share with workspace", exact: true })
    .click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Share", exact: true }).click();
  const sharedAccounts = page.getByRole("list", { name: "Shared accounts", exact: true });
  await expect(sharedAccounts.getByRole("listitem").filter({ hasText: "WireMock Dev User" })).toBeVisible();
  await expect(sidebar.getByRole("link", { name: /\(LinkedIn\)$/ })).toBeVisible();
  await expect(sidebar.getByRole("button", { name: "Connect LinkedIn", exact: true })).toHaveCount(0);
  await shot(page, "02d-shared-account", { fullPage: true });

  // Stopping sharing asks first, then gives the account back to whoever connected it.
  await sharedAccounts
    .getByRole("listitem")
    .filter({ hasText: "WireMock Dev User" })
    .getByRole("button", { name: "Stop sharing", exact: true })
    .click();
  const stopDialog = page.getByRole("alertdialog");
  await expect(stopDialog).toContainText("Posts that someone else wrote or scheduled through it are cancelled");
  await page.waitForFunction(() => document.getAnimations().every((animation) => animation.playState !== "running"));
  expect((await new AxeBuilder({ page }).include('[role="alertdialog"]').analyze()).violations).toEqual([]);
  await shot(page, "02e-stop-sharing");
  await stopDialog.getByRole("button", { name: "Stop sharing", exact: true }).click();
  await expect(page.getByText("The account is private to the person who connected it again.")).toBeVisible();
  await expect(sharedAccounts).toHaveCount(0);
  await expect(ownAccounts.getByRole("listitem").filter({ hasText: "WireMock Dev User" })).toContainText(
    "Private to you",
  );
  await expect(sidebar.getByRole("link", { name: /\(LinkedIn\)$/ })).toBeVisible();

  // A new post starts on every connected channel unless it was started from one channel.
  for (const path of [`/w/${workspace}/publishing?view=week`, `/w/${workspace}/publishing?view=queue`]) {
    await page.goto(path);
    await page.getByRole("button", { name: "New post", exact: true }).first().click();
    const picker = page.getByRole("dialog");
    await expect(picker.getByRole("button", { name: /\(LinkedIn\)$/ })).toHaveAttribute("aria-pressed", "true");
    await expect(picker.getByRole("button", { name: /\(Threads\)$/ })).toHaveAttribute("aria-pressed", "true");
    await page.keyboard.press("Escape");
    await expect(picker).toHaveCount(0);
  }
  await sidebar.getByRole("link", { name: /\(Threads\)$/ }).click();
  await expect(page.getByRole("heading", { name: "Posts on Threads", level: 1 })).toBeVisible();
  await page.getByRole("button", { name: "New post", exact: true }).first().click();
  await expect(page.getByRole("dialog").getByRole("button", { name: /\(Threads\)$/ })).toHaveAttribute("aria-pressed", "true");
  await expect(page.getByRole("dialog").getByRole("button", { name: /\(LinkedIn\)$/ })).toHaveAttribute("aria-pressed", "false");
  await page.keyboard.press("Escape");

  // One network, right away, with an image: LinkedIn receives the text.
  let since = Date.now();
  let composer = await openComposer(page, workspace, "linkedin");
  await expect(composer.getByRole("button", { name: /\(LinkedIn\)$/ })).toHaveAttribute("aria-pressed", "true");
  const single = "Single network launch note for LinkedIn readers.";
  await composer.getByLabel("Post text", { exact: true }).fill(single);
  await composer.getByRole("button", { name: "Add image", exact: true }).click();
  const picker = page.getByRole("dialog", { name: "Add images", exact: true });
  await picker.locator('input[type="file"]').setInputFiles({
    name: "launch.png",
    mimeType: "image/png",
    buffer: await page.screenshot({ clip: { x: 0, y: 0, width: 480, height: 320 } }),
  });
  // An upload is chosen for the post at once.
  await expect(picker.getByText("1 selected", { exact: true })).toBeVisible();
  await shot(page, "03a-image-picker");
  await picker.getByRole("button", { name: /^Add image/ }).click();
  await expect(composer.getByRole("region", { name: "Preview on LinkedIn" }).locator('img[src*="/media/"]')).toHaveCount(1);
  await expect(composer.locator("#post-text-count")).toContainText(`${single.length} / 3000`);
  await chooseScheduleMode(composer, "Publish now");
  await shot(page, "03-single-network-composer");
  await composer.getByRole("button", { name: "Run test post", exact: true }).click();
  await expect(composer).toHaveCount(0);
  await expect.poll(() => deliveredText(since, "linkedin", single), { timeout: 60_000 }).toBe(true);
  expect((await received(since)).some((request) => request.url.startsWith("/rest/images"))).toBe(true);
  expect(await deliveredText(since, "threads", single)).toBe(false);

  // Two networks, right away: each one receives its own text.
  since = Date.now();
  composer = await openComposer(page, workspace, "all");
  const linkedinCopy = `${"A longer LinkedIn story with context and detail. ".repeat(12)}`.trim();
  await composer.getByLabel("Post text", { exact: true }).fill(linkedinCopy);
  await expect(composer.getByRole("region", { name: "Preview on Threads" })).toContainText("over the Threads limit");
  await shot(page, "04-two-networks-shared");
  await composer.getByRole("button", { name: "Customize for each network" }).click();
  const threadsCopy = "The short Threads version of the story.";
  await composer.getByRole("button", { name: /^Edit the Threads post/ }).click();
  await composer.getByLabel("Threads post text", { exact: true }).fill(threadsCopy);
  await chooseScheduleMode(composer, "Publish now");
  // The send button turns enabled once Threads fits; let its fade finish before checking contrast.
  await expect(composer.getByRole("button", { name: "Run test post", exact: true })).toHaveCSS("opacity", "1");
  await shot(page, "05-two-networks-customized");
  expect((await new AxeBuilder({ page }).include('[role="dialog"]').analyze()).violations).toEqual([]);
  await composer.getByRole("button", { name: "Run test post", exact: true }).click();
  await expect(composer).toHaveCount(0);
  await expect.poll(() => deliveredText(since, "linkedin", linkedinCopy.slice(0, 60)), { timeout: 60_000 }).toBe(true);
  await expect.poll(() => deliveredText(since, "threads", threadsCopy), { timeout: 60_000 }).toBe(true);
  expect(await deliveredText(since, "threads", linkedinCopy.slice(0, 60))).toBe(false);

  // Both test posts end as test-mode results, never as public posts.
  await page.goto(`/w/${workspace}/publishing?view=list&network=all`);
  await expect(page.getByText("Test mode").first()).toBeVisible();
  await shot(page, "06-sent-list");

  // A post that went out live opens read-only beside its calendar entry, with a link to it; a test
  // result opens there too, with what can still be done to it. WireMock runs end in test mode, so the
  // live result is set here.
  const urn = "urn:li:share:7280000000000000001";
  sql(
    `UPDATE publications SET state='published', external_id='${urn}' FROM posts
     WHERE publications.post_id=posts.id AND posts.body='${single}'`,
  );
  await page.goto(`/w/${workspace}/publishing?view=month&network=all`);
  await page.getByRole("button", { name: new RegExp(single) }).click();
  const published = page.getByRole("dialog", { name: /^Published post by / });
  await expect(published).toContainText(single);
  await expect(published).toContainText(new Intl.DateTimeFormat("en", { month: "short", day: "numeric" }).format(new Date()));
  await expect(published.getByRole("link", { name: "Go to live post" })).toHaveAttribute(
    "href",
    `https://www.linkedin.com/feed/update/${urn}/`,
  );
  await expect(published.locator('img[src*="/media/"]')).toHaveCount(1);
  await expect(page.getByRole("button", { name: "Run test post", exact: true })).toHaveCount(0);
  await shot(page, "06a-published-popover");
  expect((await new AxeBuilder({ page }).include('[role="dialog"]').analyze()).violations).toEqual([]);
  await expect(published.getByRole("button", { name: "Publish now" })).toHaveCount(0);
  await expect(published.getByRole("button", { name: "Edit post" })).toHaveCount(0);
  await published.getByRole("button", { name: "Open the full post" }).click();
  await expect(published).toHaveCount(0);
  const full = page.getByRole("dialog", { name: /^Published / });
  await expect(full).toContainText(single);
  await expect(full.getByRole("link", { name: "Go to live post" })).toBeVisible();
  await expect(full.getByLabel("Post text", { exact: true })).toHaveCount(0);
  await page.keyboard.press("Escape");
  // A test result went out too, to WireMock: it opens read-only, like a published post. The Threads
  // result may still be on its way out; the open post follows it until it lands.
  await page.getByRole("button", { name: new RegExp(threadsCopy) }).click();
  const result = page.getByRole("dialog", { name: /^Published post by / });
  await expect(result).toContainText("Test mode", { timeout: 60_000 });
  await expect(result).toContainText(threadsCopy);
  for (const name of ["Publish now", "Edit post", "Reschedule"]) {
    await expect(result.getByRole("button", { name })).toHaveCount(0);
  }
  await shot(page, "06b-test-result-popover");
  await result.getByRole("button", { name: "Open the full post" }).click();
  const wholeResult = page.getByRole("dialog", { name: /^Published / });
  await expect(wholeResult.getByRole("button", { name: "Publish now" })).toHaveCount(0);
  await expect(wholeResult.getByRole("button", { name: "Edit post" })).toHaveCount(0);
  await page.keyboard.press("Escape");

  // Opened from the list, a test result opens in the read-only details dialog.
  await page.goto(`/w/${workspace}/publishing?view=list&network=all`);
  await page.getByRole("button", { name: new RegExp(threadsCopy) }).first().click();
  const listResult = page.getByRole("dialog", { name: /^Published / });
  await expect(listResult).toContainText(threadsCopy);
  await expect(listResult.getByLabel("Post text", { exact: true })).toHaveCount(0);
  await page.keyboard.press("Escape");

  // Two networks, scheduled from a calendar slot: both appear on the calendar, nothing is sent yet.
  since = Date.now();
  await page.goto(`/w/${workspace}/publishing?view=week&network=all`);
  const tomorrow = await page.evaluate(() => {
    const day = new Date(Date.now() + 86_400_000);
    return `${day.getFullYear()}-${String(day.getMonth() + 1).padStart(2, "0")}-${String(day.getDate()).padStart(2, "0")}`;
  });
  if (!(await page.locator(`[data-calendar-slot="${tomorrow}-10"]`).count())) {
    await page.getByRole("button", { name: "Next", exact: true }).click();
  }
  await page.locator(`[data-calendar-slot="${tomorrow}-10"]`).click();
  composer = page.getByRole("dialog");
  await composer.getByLabel("Post text", { exact: true }).fill("Scheduled for both networks.");
  await composer.getByRole("button", { name: "Customize for each network" }).click();
  // The date opens as one panel: the calendar, the time in the reader's zone, and the other ways to send.
  await composer.getByRole("button", { name: /, choose when to publish$/ }).click();
  await expect(page.locator('[data-slot="calendar-cell-trigger"]').first()).toBeVisible();
  await expect(page.getByLabel("Time", { exact: true })).toHaveValue("10:00");
  await waitForSettledAnimations(page);
  await shot(page, "07a-date-panel");
  expect((await new AxeBuilder({ page }).include('[role="dialog"]').analyze()).violations).toEqual([]);
  await page.getByRole("button", { name: "Done", exact: true }).click();
  await composer.getByRole("button", { name: "Schedule", exact: true }).click();
  await expect(composer).toHaveCount(0);
  await expect(page.getByRole("button", { name: /Scheduled for both networks/ })).toHaveCount(2);
  await shot(page, "07-scheduled-calendar");
  expect(await deliveredText(since, "linkedin", "Scheduled for both networks.")).toBe(false);

  // A scheduled post opens beside its entry with what can still be done to it, and whole in a dialog.
  // An hour's entries sit beside the button that creates a post in it, in the same cell.
  const entryAt = (hour) =>
    page
      .getByRole("gridcell")
      .filter({ has: page.locator(`[data-calendar-slot="${tomorrow}-${hour}"]`) })
      .getByRole("button", { name: /Scheduled for both networks/ });
  await entryAt(10).first().click();
  let scheduled = page.getByRole("dialog", { name: /^Post by / });
  await expect(scheduled).toContainText("Scheduled for both networks.");
  await expect(scheduled.getByRole("button", { name: "Publish now" })).toBeVisible();
  await expect(scheduled.getByRole("button", { name: "Edit post" })).toBeVisible();
  await scheduled.getByRole("button", { name: "More actions" }).click();
  for (const item of ["Move to drafts", "Duplicate post", "Cancel sending"]) {
    await expect(page.getByRole("menuitem", { name: item })).toBeVisible();
  }
  await expect(page.getByRole("menuitem", { name: "Delete post" })).toHaveCount(0);
  await waitForSettledAnimations(page);
  await shot(page, "07b-scheduled-popover-menu");
  await page.keyboard.press("Escape");
  await expect(scheduled).toBeVisible();
  expect((await new AxeBuilder({ page }).include('[role="dialog"]').analyze()).violations).toEqual([]);
  await scheduled.getByRole("button", { name: "Open the full post" }).click();
  const whole = page.getByRole("dialog", { name: /^Scheduled for / });
  await expect(whole).toContainText("Scheduled for both networks.");
  await expect(whole).toContainText("You created this");
  await expect(whole.getByRole("button", { name: "Publish now" })).toBeVisible();
  await waitForSettledAnimations(page);
  await shot(page, "07c-scheduled-full");
  expect((await new AxeBuilder({ page }).include('[role="dialog"]').analyze()).violations).toEqual([]);
  await page.keyboard.press("Escape");

  // Rescheduling moves the entry to its new hour, without sending anything.
  await entryAt(10).first().click();
  scheduled = page.getByRole("dialog", { name: /^Post by / });
  await scheduled.getByRole("button", { name: "Reschedule" }).click();
  const rescheduleTime = scheduled.getByLabel("Time", { exact: true });
  const rescheduleSave = scheduled.getByRole("button", { name: "Reschedule", exact: true }).last();
  await expect(rescheduleSave).toBeEnabled();
  await rescheduleTime.fill("");
  await expect(rescheduleSave).toBeDisabled();
  await rescheduleTime.fill("11:15");
  await shot(page, "07d-reschedule");
  await rescheduleSave.click();
  await expect(entryAt(11)).toHaveCount(1);
  await expect(entryAt(10)).toHaveCount(1);

  // Editing opens the composer on the post; cancelling takes it off the calendar.
  await entryAt(11).click();
  await page.getByRole("dialog", { name: /^Post by / }).getByRole("button", { name: "Edit post" }).click();
  composer = page.getByRole("dialog");
  await expect(composer.getByLabel("Post text", { exact: true })).toHaveValue("Scheduled for both networks.");
  await page.keyboard.press("Escape");
  await entryAt(11).click();
  await page.getByRole("dialog", { name: /^Post by / }).getByRole("button", { name: "More actions" }).click();
  await page.getByRole("menuitem", { name: "Cancel sending" }).click();
  await expect(entryAt(11)).toHaveCount(0);
  await expect(entryAt(10)).toHaveCount(1);
  expect(await deliveredText(since, "linkedin", "Scheduled for both networks.")).toBe(false);

  // One network, queued: it takes the next free posting slot.
  const csrf = (await page.context().cookies(base.origin)).find((cookie) => cookie.name === "XSRF-TOKEN");
  const slots = Object.fromEntries(
    [1, 2, 3, 4, 5, 6, 7].flatMap((weekday, index) => [
      [`slots[${index}][weekday]`, String(weekday)],
      [`slots[${index}][local_time]`, "23:30"],
    ]),
  );
  const response = await page.request.post(`/w/${workspace}/publishing/schedule?network=threads`, {
    headers: { "X-XSRF-TOKEN": decodeURIComponent(csrf?.value ?? "") },
    form: { time_zone: "UTC", enabled: "true", ...slots },
    maxRedirects: 0,
  });
  expect(response.status()).toBeLessThan(400);
  composer = await openComposer(page, workspace, "threads");
  await composer.getByLabel("Post text", { exact: true }).fill("Queued for the next Threads slot.");
  await chooseScheduleMode(composer, "Next free slot");
  await expect(composer.getByText(/^Next free slot: /)).toBeVisible();
  await composer.getByRole("button", { name: "Queue test post", exact: true }).click();
  await expect(composer).toHaveCount(0);
  await expect(page).toHaveURL(/view=queue/);
  await expect(page.getByRole("region", { name: "Queue by day" }).getByRole("paragraph").filter({ hasText: "Queued for the next Threads slot." })).toBeVisible();
  await shot(page, "08-queue");

  // The two-network composer stays usable in dark mode and on a phone.
  await page.emulateMedia({ colorScheme: "dark" });
  await expect(page.locator("html")).toHaveClass(/\bdark\b/);
  composer = await openComposer(page, workspace, "all");
  await composer.getByLabel("Post text", { exact: true }).fill(linkedinCopy);
  await composer.getByRole("button", { name: "Customize for each network" }).click();
  await composer.getByRole("button", { name: /^Edit the Threads post/ }).click();
  await composer.getByLabel("Threads post text", { exact: true }).fill(threadsCopy);
  await expect(composer.getByRole("button", { name: "Schedule", exact: true })).toBeVisible();
  await expect(composer.getByRole("button", { name: "Save draft", exact: true })).toHaveCSS("opacity", "1");
  await waitForSettledAnimations(page);
  await shot(page, "09-customized-dark");
  expect((await new AxeBuilder({ page }).include('[role="dialog"]').analyze()).violations).toEqual([]);
  await page.keyboard.press("Escape");
  await page.emulateMedia({ colorScheme: "light" });
  await page.setViewportSize({ width: 390, height: 844 });
  composer = await openComposer(page, workspace, "all");
  await composer.getByLabel("Post text", { exact: true }).fill(linkedinCopy);
  await composer.getByRole("button", { name: "Customize for each network" }).click();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  await shot(page, "10-customized-phone");
  await composer.getByRole("button", { name: /^Edit the Threads post/ }).click();
  await composer.getByRole("button", { name: "Preview", exact: true }).click();
  await expect(composer.getByRole("region", { name: "Preview on Threads" })).toBeVisible();
  await shot(page, "11-preview-phone");
});
