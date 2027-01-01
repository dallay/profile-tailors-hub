import AxeBuilder from "@axe-core/playwright";
import { execFileSync } from "node:child_process";
import { createCipheriv, createDecipheriv, createHash, createHmac, randomBytes } from "node:crypto";
import { expect, test } from "@playwright/test";
import { verifyWorkspaceTour } from "./fixtures/guided-tour.mjs";
import { enroll, logOffsets, logSince, makeWorkspace, password, sql } from "./fixtures/pt-hub.mjs";

const base = new URL(process.env.PT_HUB_SMOKE_URL);

async function signOut(page) {
  await page.getByRole("button", { name: "Open account menu" }).click();
  await page.getByRole("menuitem", { name: "Sign out" }).click();
}

// Signs a new user up and returns their workspace and a sender for its LinkedIn Social endpoints.
async function startSocial(page, user) {
  await enroll(page, user);
  const socialHref = await page
    .getByRole("navigation", { name: "Products" })
    .getByRole("link", { name: "Social", exact: true })
    .getAttribute("href");
  const workspace = /\/w\/([0-9a-f-]{36})\/publishing/.exec(socialHref ?? "")?.[1];
  expect(workspace).toBeDefined();
  const csrf = (await page.context().cookies(base.origin)).find((cookie) => cookie.name === "XSRF-TOKEN");
  const headers = { Accept: "application/json", "X-XSRF-TOKEN": decodeURIComponent(csrf?.value ?? "") };
  const send = async (path, options) => {
    const url = new URL(`/w/${workspace}/publishing/${path}?network=linkedin`, base).toString();
    const response = await page.request.post(url, { headers, maxRedirects: 0, ...options });
    expect(response.status(), path).toBeLessThan(400);
  };
  // Ideas live on their own board, outside Social.
  const idea = async (data) => {
    const response = await page.request.post(new URL(`/w/${workspace}/ideas`, base).toString(), { headers, data });
    expect(response.status(), "ideas").toBeLessThan(400);
  };
  return { workspace, send, idea };
}

const socialVariants = [
  { name: "desktop-light-en", width: 1280, height: 900, theme: "light", language: "en" },
  { name: "desktop-dark-es", width: 1280, height: 900, theme: "dark", language: "es" },
  { name: "mobile-dark-en", width: 390, height: 844, theme: "dark", language: "en" },
  { name: "mobile-light-es", width: 390, height: 844, theme: "light", language: "es" },
];

async function showVariant(page, variant, path) {
  await page.context().addCookies(
    ["language", "theme"].map((key) => ({ name: `pt_${key}`, value: variant[key], url: base.origin })),
  );
  await page.setViewportSize({ width: variant.width, height: variant.height });
  await page.goto(path);
  return variant.language === "en";
}

async function captureVariant(page, name) {
  if (process.env.SAAS_SCREENSHOT_DIR) {
    await page.screenshot({ path: `${process.env.SAAS_SCREENSHOT_DIR}/${name}.png`, fullPage: true, animations: "disabled" });
  }
}

async function localDateTime(page, offsetMinutes) {
  return page.evaluate((offset) => {
    const date = new Date();
    const weekday = date.getDay();
    date.setMinutes(date.getMinutes() + offset, 0, 0);
    const pad = (value) => String(value).padStart(2, "0");
    return {
      value: `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}`,
      epoch: date.getTime(),
      crossesWeek: date.getDay() < weekday,
    };
  }, offsetMinutes);
}

/** Chooses when the composer sends the post: now, at the next free slot, or on a picked date. */
async function chooseScheduleMode(page, mode, english = false) {
  const labels = {
    now: english ? "Publish now" : "Publicar ahora",
    next: english ? "Next free slot" : "Próximo hueco libre",
    custom: english ? "Pick a date" : "Elegir fecha",
  };
  await page.getByRole("button", { name: english ? /, choose when to publish$/ : /, elegir cuándo publicar$/ }).click();
  const option = page.getByRole("menuitemradio", { name: labels[mode], exact: true });
  // A picked date opens on its calendar; the other ways to send sit one step back.
  const more = page.getByRole("button", { name: english ? "More posting actions" : "Más opciones de publicación" });
  await expect(option.or(more)).toBeVisible();
  if (!(await option.isVisible())) await more.click();
  await option.click();
}

/** Moves the month view to the month of `day`, which may be the current one or the next. */
async function showMonthOf(page, day, english) {
  const label = new Intl.DateTimeFormat(english ? "en-US" : "es-ES", { month: "long", year: "numeric", timeZone: "UTC" }).format(day);
  const period = page.getByTestId("calendar-period");
  // A month label names no days, so wait until the week label has gone.
  await expect(period).not.toHaveText(/\d+ –/);
  if ((await period.textContent())?.trim() !== label) {
    await page.getByRole("button", { name: english ? "Next" : "Siguiente" }).click();
  }
  await expect(period).toHaveText(label);
}

/** Picks a wall time in the composer's date picker, switching it to an exact date first. */
async function pickSchedule(page, value, english = false) {
  const picker = schedulePicker(page, english);
  if (!(await picker.isVisible())) await chooseScheduleMode(page, "custom", english);
  const calendar = page.locator('[data-slot="calendar-cell-trigger"]').first();
  await page.waitForTimeout(200); // let a panel that is opening settle before deciding
  if (!(await calendar.isVisible())) await picker.getByRole("button").first().click();
  const cells = page.locator('[data-slot="calendar-cell-trigger"]:not([data-outside-view])');
  await expect(cells.first()).toBeVisible();
  const day = cells.and(page.locator(`[data-value="${value.slice(0, 10)}"]`));
  if (!(await day.count())) await page.locator('[data-slot="calendar-next-button"]').click();
  await day.click();
  await page.getByLabel(english ? "Time" : "Hora", { exact: true }).fill(value.slice(11, 16));
  await expect(picker).toHaveAttribute("data-value", value);
  await page.getByRole("button", { name: english ? "Done" : "Listo", exact: true }).click();
}

function schedulePicker(page, english = false) {
  return page.getByRole("group", { name: english ? "Schedule for" : "Programar para", exact: true });
}

test("two accounts share an invited workspace without leaking the owner’s private space", async ({
  browser,
}) => {
  test.setTimeout(150_000);
  const ownerContext = await browser.newContext({ viewport: { width: 1440, height: 900 } });
  const memberContext = await browser.newContext({ viewport: { width: 390, height: 844 }, timezoneId: "UTC" });
  try {
    const owner = await ownerContext.newPage();
    const member = await memberContext.newPage();
    await enroll(owner, { name: "Workspace Owner", email: "owner@example.test" });
    const privatePath = await makeWorkspace(owner, "Private Space");
    const sharedPath = await makeWorkspace(owner, "Shared Space");
    const sharedWorkspace = /\/workspaces\/([0-9a-f-]{36})/.exec(sharedPath)?.[1];
    expect(sharedWorkspace).toBeDefined();

    await owner.getByRole("tab", { name: "Invitations" }).click();
    await owner.getByLabel("Invite email").fill("member@example.test");
    await owner.getByRole("button", { name: "Generate invitation link" }).click();
    const inviteInput = owner.getByLabel("Copy this link now.");
    await expect(inviteInput).toBeVisible();
    const invite = new URL(await inviteInput.inputValue());
    expect(invite.origin).toBe(base.origin);
    expect(invite.hash).toMatch(/^#invite=[a-f0-9]{64}$/);

    await enroll(member, {
      name: "Invited Member",
      email: "member@example.test",
      invite: invite.href,
    });
    await member.goto("/workspaces");
    await expect(member.getByText("Shared Space", { exact: false })).toBeVisible();
    await expect(member.getByText("Private Space", { exact: false })).toHaveCount(0);
    const foreignRead = await member.request.get(privatePath, { maxRedirects: 0 });
    const csrf = (await memberContext.cookies(base.origin)).find(
      (cookie) => cookie.name === "XSRF-TOKEN",
    );
    expect(Boolean(csrf), "browser CSRF cookie").toBe(true);
    const foreignSelect = await member.request.post(privatePath + "/select", {
      data: {},
      headers: { Accept: "application/json", "X-XSRF-TOKEN": decodeURIComponent(csrf.value) },
      maxRedirects: 0,
    });
    expect(foreignRead.status()).toBe(404);
    expect(foreignSelect.status()).toBe(404);

    const row = member.getByRole("row").filter({ hasText: "Shared Space" });
    await row.getByRole("button", { name: "Actions for Shared Space" }).click();
    await member.getByRole("menuitem", { name: "Switch workspace" }).click();
    await expect(member).toHaveURL(new URL("/", base).href);
    await expect(member.getByRole("heading", { name: "Invitations", exact: true })).toHaveCount(0);

    execFileSync(process.env.PT_HUB_SMOKE_BIN, ["outbox:dispatch"], {
      cwd: "apps/hub",
      stdio: "ignore",
    });
    await member.goto("/");
    await expect(member.getByRole("heading", { name: "Overview", exact: true })).toBeVisible();
    await expect(member.locator('[data-workspace-tour="workspace"]')).toContainText("Shared Space");
    await expect(member.getByText("Invitation accepted", { exact: true })).toBeVisible();
    await expect(member.getByText("Open invitations", { exact: true })).toHaveCount(0);

    await member.setViewportSize({ width: 1280, height: 900 });
    await member.getByRole("link", { name: "Social", exact: true }).click();
    await expect(member.getByRole("heading", { name: "Posts across all channels" })).toBeVisible();
    await expect(member.getByRole("heading", { name: "No posts yet" })).toBeVisible();
    await expect(member.getByText("Posts you create appear here.")).toBeVisible();
    const lightA11y = await new AxeBuilder({ page: member }).analyze();
    expect(lightA11y.violations).toEqual([]);

    await member.getByRole("button", { name: "Language: EN", exact: true }).click();
    await member.getByRole("menuitemradio", { name: "Español ES", exact: true }).click();
    await expect(member.locator("html")).toHaveAttribute("lang", "es");
    await expect(member.getByRole("heading", { name: "Aún no hay publicaciones" })).toBeVisible();
    await member.getByRole("button", { name: "Cambiar tema" }).click();
    await member.getByRole("menuitemradio", { name: "Oscuro" }).click();
    await expect(member.locator("html")).toHaveClass(/dark/);
    await expect(member.getByRole("menu")).toBeHidden();
    const darkA11y = await new AxeBuilder({ page: member }).analyze();
    expect(darkA11y.violations).toEqual([]);

    // Social opens on every channel; this journey works on LinkedIn.
    await member.goto(`${new URL(member.url()).pathname}?network=linkedin`);
    await expect(member).toHaveURL(/\/w\/[0-9a-f-]{36}\/publishing\?network=linkedin$/);
    await member.getByRole("button", { name: "Conectar simulador" }).click();
    await expect(member.getByRole("button", { name: "Desconectar" })).toBeVisible();
    await member.getByRole("button", { name: "Nueva publicación" }).click();
    await member.getByLabel("Texto", { exact: true }).fill("Borrador inicial");
    await member.getByRole("button", { name: "Guardar borrador" }).click();
    const draft = member.getByRole("button", { name: /Borrador inicial/ });
    await expect(draft).toBeVisible();
    await draft.click();
    await member.getByLabel("Texto", { exact: true }).fill("Publicación editada para LinkedIn");
    const past = await localDateTime(member, -2);
    await pickSchedule(member, past.value);
    await member.getByRole("button", { name: "Programar", exact: true }).click();
    await expect(member.getByRole("alert")).toContainText("Elige una hora futura sin ambigüedad.");

    // The test must own the publication boundary, not race the scheduler at the next minute.
    const scheduled = await localDateTime(member, 10);
    await pickSchedule(member, scheduled.value);
    await member.getByRole("button", { name: "Programar", exact: true }).click();
    const calendarEntry = member.getByRole("button", { name: /Publicación editada para LinkedIn/ });
    await expect(calendarEntry).toBeVisible();
    await member.getByRole("button", { name: "Semana", exact: true }).click();
    const weekCalendar = member.getByRole("region", {
      name: "Calendario semanal de publicaciones",
    });
    await expect(weekCalendar.getByRole("rowheader")).toHaveCount(24);
    await expect(weekCalendar.getByRole("columnheader")).toHaveCount(8);
    if (scheduled.crossesWeek) await member.getByRole("button", { name: "Hoy", exact: true }).click();
    await expect(weekCalendar.locator('th[aria-current="date"]')).toHaveCount(1);
    if (scheduled.crossesWeek) await member.getByRole("button", { name: "Siguiente", exact: true }).click();
    await expect(calendarEntry).toBeVisible();
    await expect(calendarEntry.locator("xpath=..").locator("[data-calendar-slot]")).toHaveAttribute(
      "data-calendar-slot",
      `${scheduled.value.slice(0, 10)}-${Number(scheduled.value.slice(11, 13))}`,
    );
    if (process.env.SAAS_SCREENSHOT_DIR)
      await member.screenshot({
        path: `${process.env.SAAS_SCREENSHOT_DIR}/publishing-calendar.png`,
        animations: "disabled",
      });
    await member.getByRole("button", { name: "Siguiente", exact: true }).click();
    const nextWeekSlot = weekCalendar.locator('[data-calendar-slot][tabindex="0"]');
    await expect(nextWeekSlot).toBeEnabled();
    const nextSlot = /^([\d-]+)-(\d{1,2})$/.exec(
      (await nextWeekSlot.getAttribute("data-calendar-slot")) ?? "",
    );
    expect(nextSlot).not.toBeNull();
    await nextWeekSlot.click();
    await expect(schedulePicker(member)).toHaveAttribute(
      "data-value",
      `${nextSlot[1]}T${String(nextSlot[2]).padStart(2, "0")}:00`,
    );
    await member.keyboard.press("Escape");
    await member.getByRole("button", { name: "Anterior", exact: true }).click();
    await expect(calendarEntry).toBeVisible();
    await expect(member.getByRole("button", { name: "Nueva publicación" })).toBeVisible();
    await member.getByRole("link", { name: "Cola", exact: true }).click();
    await expect(member).toHaveURL(/view=queue/);
    await expect(member.getByRole("heading", { name: "Cola", exact: true })).toBeVisible();
    await expect(
      member.getByRole("button", { name: /Publicación editada para LinkedIn/ }),
    ).toBeVisible();
    await member.getByRole("link", { name: "Publicadas", exact: true }).click();
    await expect(member).toHaveURL(/view=published/);
    await expect(
      member.getByRole("button", { name: /Publicación editada para LinkedIn/ }),
    ).toHaveCount(0);
    await member.getByRole("link", { name: "Calendario", exact: true }).click();
    await expect(member).toHaveURL(/view=week/);
    await expect(calendarEntry).toBeVisible();
    expect(await member.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(
      1280,
    );
    await member.setViewportSize({ width: 390, height: 844 });
    expect(await member.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(
      390,
    );
    if (process.env.SAAS_SCREENSHOT_DIR)
      await member.screenshot({
        path: `${process.env.SAAS_SCREENSHOT_DIR}/social-mobile.png`,
        animations: "disabled",
      });
    await member.setViewportSize({ width: 1280, height: 900 });

    // Advance only this synthetic fixture's due timestamp after the scheduled-state UI checks.
    // The running scheduler and worker still perform normal dispatch, authorization and delivery.
    const updatedPost = sql(`UPDATE publications d SET due_at = EXTRACT(EPOCH FROM clock_timestamp())::bigint - 1
      FROM posts p JOIN users u ON u.id = p.user_id
      WHERE d.post_id = p.id AND p.workspace_id = '${sharedWorkspace}'
        AND u.email = 'member@example.test' AND p.body = 'Publicación editada para LinkedIn'
        AND p.network = 'linkedin' AND d.driver = 'simulated' AND d.state = 'scheduled'
        AND d.due_at = ${scheduled.epoch / 1000}
      RETURNING d.post_id`);
    expect(updatedPost, "exactly one scheduled fixture advanced").toMatch(/^[0-9a-f-]{36}$/);
    await member.getByRole("button", { name: "Lista", exact: true }).click();
    await expect(member.getByRole("button", { name: "Lista", exact: true })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
    await expect(member).toHaveURL(/view=list/);
    await expect
      .poll(
        async () => {
          await member.reload();
          return member.getByText("Publicada", { exact: true }).count();
        },
        { timeout: 65_000, intervals: [1000] },
      )
      .toBeGreaterThan(0);
    await expect(member.getByText("Publicada", { exact: true })).toBeVisible();
    await expect(member.getByText(/simulated:[0-9a-f-]{36}/)).toHaveCount(0);
    const deliveredExternalId = sql(
      `SELECT external_id FROM publications WHERE post_id = '${updatedPost}' AND state = 'published'`,
    );
    expect(deliveredExternalId).toMatch(/^simulated:[0-9a-f-]{36}$/);
    await member.getByRole("link", { name: "Publicadas", exact: true }).click();
    await expect(member).toHaveURL(/view=published/);
    await expect(member.getByRole("heading", { name: "Publicadas", exact: true })).toBeVisible();
    await expect(
      member.getByRole("button", { name: /Publicación editada para LinkedIn/ }),
    ).toBeVisible();

    // A draft is shared with the workspace: the owner reads it, attributed to its author, and may
    // delete it, but only its author sends it through their own connection.
    await member.getByRole("button", { name: "Nueva publicación" }).click();
    await member.getByLabel("Texto", { exact: true }).fill("Borrador compartido");
    await member.getByRole("button", { name: "Guardar borrador" }).click();
    // A new post starts on every channel it can go to: here LinkedIn and drafts-only Threads.
    await expect(member.getByRole("button", { name: /Borrador compartido/ })).toHaveCount(2);
    await owner.goto(`/w/${sharedWorkspace}/publishing?view=drafts&network=linkedin`);
    await expect(owner.getByRole("heading", { name: "Drafts", exact: true })).toBeVisible();
    const sharedDraft = owner.getByRole("button", { name: /Borrador compartido/ });
    await expect(sharedDraft).toContainText("By Invited Member");
    await expect(owner.getByText("Private", { exact: true })).toHaveCount(0);
    await sharedDraft.click();
    const composer = owner.getByRole("dialog");
    await expect(
      composer.getByText("Only Invited Member can send this post, through their own connection."),
    ).toBeVisible();
    await expect(composer.getByRole("button", { name: "Schedule", exact: true })).toHaveCount(0);
    await expect(schedulePicker(composer, true)).toHaveCount(0);
    await expect(composer.getByRole("button", { name: "Publish now" })).toHaveCount(0);
    await expect(composer.getByRole("button", { name: "Save draft" })).toBeVisible();
    await expect(composer.getByRole("button", { name: "Delete draft" })).toBeVisible();
    if (process.env.SAAS_SCREENSHOT_DIR)
      await owner.screenshot({
        path: `${process.env.SAAS_SCREENSHOT_DIR}/social-shared-draft-owner.png`,
        animations: "disabled",
      });
    await owner.keyboard.press("Escape");

    await member.getByRole("button", { name: "Idioma: ES", exact: true }).click();
    await member.getByRole("menuitemradio", { name: "English EN", exact: true }).click();
    await member.getByRole("button", { name: "Change theme" }).click();
    await member.getByRole("menuitemradio", { name: "Light" }).click();
    await member.setViewportSize({ width: 390, height: 844 });
    await member.goto("/");

    await expect(member.getByRole("button", { name: "Change theme" })).toBeVisible();
    await expect(member.getByRole("button", { name: "Language: EN", exact: true })).toBeVisible();
    await member.getByRole("button", { name: "Toggle navigation" }).click();
    await member
      .getByRole("navigation", { name: "Product navigation" })
      .getByRole("link", { name: "Workspaces", exact: true })
      .click();
    await expect(member).toHaveURL(/\/workspaces$/);
    await expect(member.getByRole("row").filter({ hasText: "Shared Space" })).toBeVisible();
    await expect
      .poll(() => member.evaluate(() => history.state?.page instanceof ArrayBuffer))
      .toBe(true);
    await member.getByRole("button", { name: "Toggle navigation" }).click();
    await signOut(member);
    await expect(member).toHaveURL(/\/login$/);
    await member.goBack({ waitUntil: "commit", timeout: 5000 });
    await expect(member).toHaveURL(/\/login$/);
    await expect(member.getByText("Shared Space", { exact: false })).toHaveCount(0);
    await member.goto(sharedPath);
    await expect(member).toHaveURL(/\/login$/);
  } finally {
    await memberContext.close();
    await ownerContext.close();
  }
});

test("Social shares an author's private posts once an owner approves, and undo keeps edited ones shared", async ({
  browser,
}) => {
  test.setTimeout(240_000);
  const ownerContext = await browser.newContext();
  const memberContext = await browser.newContext();
  try {
    const owner = await ownerContext.newPage();
    const member = await memberContext.newPage();
    await enroll(owner, { name: "Transfer Owner", email: "transfer-owner@example.test" });
    const workspace = /\/workspaces\/([0-9a-f-]{36})/.exec(await makeWorkspace(owner, "Transfer Space"))?.[1];
    expect(workspace).toBeDefined();
    await enroll(member, { name: "Transfer Member", email: "transfer-member@example.test" });
    sql(`INSERT INTO workspace_memberships(workspace_id, user_id, role)
         SELECT '${workspace}', id, 'member' FROM users WHERE email = 'transfer-member@example.test'`);

    // Two drafts written before sharing existed: private to their author, owners included.
    const drafts = `/w/${workspace}/publishing?view=drafts&network=linkedin`;
    const preferences = `/w/${workspace}/publishing?view=preferences&network=linkedin`;
    await member.goto(drafts);
    // Drafts of a channel the member never connected, as old ones are; the composer needs a connection.
    const memberCsrf = (await memberContext.cookies(base.origin)).find((cookie) => cookie.name === "XSRF-TOKEN");
    for (const body of ["Legacy draft one", "Legacy draft two"]) {
      const response = await member.request.post(
        new URL(`/w/${workspace}/publishing/posts?network=linkedin`, base).toString(),
        {
          data: { action: "save", body, request_key: `legacy-${body}` },
          headers: { Accept: "application/json", "X-XSRF-TOKEN": decodeURIComponent(memberCsrf?.value ?? "") },
        },
      );
      expect(response.ok()).toBe(true);
    }
    await member.reload();
    for (const body of ["Legacy draft one", "Legacy draft two"])
      await expect(member.getByRole("button", { name: new RegExp(body) })).toBeVisible();
    sql(`UPDATE posts SET visibility = 'private' WHERE workspace_id = '${workspace}' AND body LIKE 'Legacy draft%'`);
    await owner.goto(drafts);
    await expect(owner.getByRole("button", { name: /Legacy draft/ })).toHaveCount(0);

    // The author asks; nothing moves before an owner approves.
    await member.goto(preferences);
    const sharing = member.getByRole("heading", { name: "Workspace sharing", exact: true });
    await expect(sharing).toBeVisible();
    await member.getByRole("checkbox", { name: "Posts (2)" }).click();
    await member.getByRole("button", { name: "Preview", exact: true }).click();
    await expect(member.getByText("Moves: 2 posts", { exact: true })).toBeVisible();
    await expect(member.getByText("A workspace owner approves before anything moves.")).toBeVisible();
    await member.getByRole("button", { name: "Ask to share", exact: true }).click();
    await expect(member.getByText("You asked to share 2 posts.")).toBeVisible();
    await owner.goto(drafts);
    await expect(owner.getByRole("button", { name: /Legacy draft/ })).toHaveCount(0);

    await owner.goto(preferences);
    const request = owner.getByRole("listitem").filter({ hasText: "Transfer Member" });
    await expect(request).toContainText("2 posts");
    await expect(request).toContainText("Waiting for an owner");
    await captureVariant(owner, "social-transfer-owner-pending-desktop-light-en");
    const sharingA11y = await new AxeBuilder({ page: owner }).include('[aria-labelledby="workspace-sharing-title"]').analyze();
    expect(sharingA11y.violations).toEqual([]);
    await request.getByRole("button", { name: "Approve", exact: true }).click();
    await expect(request).toContainText("Shared");
    await owner.goto(drafts);
    await expect(owner.getByRole("button", { name: /Legacy draft/ })).toHaveCount(2);

    // The author edits one after the move, so undo keeps that one shared and says so.
    await member.goto(drafts);
    await member.getByRole("button", { name: /Legacy draft two/ }).click();
    await member.getByLabel("Post text", { exact: true }).fill("Legacy draft two, edited");
    await member.getByRole("button", { name: "Save draft" }).click();
    await expect(member.getByRole("button", { name: /Legacy draft two, edited/ })).toBeVisible();

    await owner.goto(preferences);
    await owner.getByRole("listitem").filter({ hasText: "Transfer Member" }).getByRole("button", { name: "Undo" }).click();
    const confirm = owner.getByRole("alertdialog");
    await expect(confirm).toContainText("Private again for Transfer Member: 1 item.");
    await expect(confirm).toContainText("1 item was changed since and stays shared.");
    if (process.env.SAAS_SCREENSHOT_DIR)
      await owner.screenshot({
        path: `${process.env.SAAS_SCREENSHOT_DIR}/social-transfer-owner-undo-desktop-light-en.png`,
        animations: "disabled",
      });
    await confirm.getByRole("button", { name: "Make private", exact: true }).click();
    await expect(owner.getByRole("listitem").filter({ hasText: "Transfer Member" })).toContainText("Undone");
    await owner.goto(drafts);
    await expect(owner.getByRole("button", { name: /Legacy draft two, edited/ })).toBeVisible();
    await expect(owner.getByRole("button", { name: /Legacy draft one/ })).toHaveCount(0);

    // The card reads in both languages, themes and widths.
    for (const [page, variant] of [
      [member, { name: "member-desktop-dark-es", width: 1280, height: 900, theme: "dark", language: "es" }],
      [owner, { name: "owner-mobile-dark-en", width: 390, height: 844, theme: "dark", language: "en" }],
      [member, { name: "member-mobile-light-es", width: 390, height: 844, theme: "light", language: "es" }],
    ]) {
      const english = await showVariant(page, variant, preferences);
      await expect(page.locator("html")).toHaveAttribute("data-theme-mode", variant.theme);
      await expect(
        page.getByRole("heading", {
          name: english ? "Workspace sharing" : "Compartir con el espacio de trabajo",
          exact: true,
        }),
      ).toBeVisible();
      await expect(page.getByRole("listitem").filter({ hasText: english ? "Transfer Member" : "Tú" })).toContainText(
        english ? "Undone" : "Deshecha",
      );
      await captureVariant(page, `social-transfer-${variant.name}`);
    }
  } finally {
    await memberContext.close();
    await ownerContext.close();
  }
});

test("Social members ask an owner to share their channel account, and the owner decides", async ({ browser }) => {
  test.setTimeout(240_000);
  const ownerContext = await browser.newContext();
  const memberContext = await browser.newContext();
  try {
    const owner = await ownerContext.newPage();
    const member = await memberContext.newPage();
    await enroll(owner, { name: "Account Owner", email: "account-owner@example.test" });
    const workspace = /\/workspaces\/([0-9a-f-]{36})/.exec(await makeWorkspace(owner, "Account Share Space"))?.[1];
    expect(workspace).toBeDefined();
    await enroll(member, { name: "Account Member", email: "account-member@example.test" });
    sql(`INSERT INTO workspace_memberships(workspace_id, user_id, role)
         SELECT '${workspace}', id, 'member' FROM users WHERE email = 'account-member@example.test'`);
    const preferences = `/w/${workspace}/publishing?view=preferences&network=linkedin`;
    const card = (page) => page.locator('[aria-labelledby="account-sharing-title"]');

    // Nothing connected yet: the card says so instead of offering to share.
    await member.goto(preferences);
    await expect(member.getByRole("heading", { name: "Channel accounts", exact: true })).toBeVisible();
    await expect(card(member)).toContainText("You have no connected accounts here.");
    await member.getByRole("button", { name: "Connect simulator", exact: true }).click();
    await expect(member.getByRole("button", { name: "Disconnect", exact: true })).toBeVisible();
    const memberAccount = card(member)
      .getByRole("list", { name: "Your accounts", exact: true })
      .getByRole("listitem")
      .filter({ hasText: "LinkedIn account" });
    await expect(memberAccount).toContainText("Private to you");
    await captureVariant(member, "social-account-share-member-before-desktop-light-en");

    // The owner sees neither the member's private account nor a request yet.
    await owner.goto(preferences);
    await expect(card(owner)).toContainText("You have no connected accounts here.");
    await expect(card(owner)).toContainText("No requests are waiting.");

    // The member asks; nothing is shared until an owner decides.
    await memberAccount.getByRole("button", { name: "Ask an owner to share", exact: true }).click();
    await expect(card(member).getByRole("status")).toHaveText("Request sent. An owner of this workspace decides.");
    await expect(memberAccount).toContainText("Waiting for an owner");
    await expect(memberAccount).toContainText("Private to you");

    // A stale decision: the member withdraws while the owner's page still offers to approve.
    await owner.goto(preferences);
    const request = card(owner).getByRole("listitem").filter({ hasText: "Account Member" });
    await expect(request).toContainText("Waiting for an owner");
    await memberAccount.getByRole("button", { name: "Withdraw request", exact: true }).click();
    await expect(card(member).getByRole("status")).toHaveText("Request withdrawn. The account stays private.");
    await request.getByRole("button", { name: "Approve", exact: true }).click();
    await owner.getByRole("alertdialog").getByRole("button", { name: "Share", exact: true }).click();
    await expect(card(owner).getByRole("alert")).toContainText("This changed in the meantime");
    await expect(request).toContainText("Withdrawn");
    expect(sql(`SELECT visibility FROM social_accounts WHERE workspace_id = '${workspace}'`)).toBe("private");

    // Asked again and rejected from the keyboard: the account stays private.
    await memberAccount.getByRole("button", { name: "Ask an owner to share", exact: true }).click();
    await expect(memberAccount).toContainText("Waiting for an owner");
    await owner.goto(preferences);
    const second = card(owner).getByRole("listitem").filter({ hasText: "Waiting for an owner" });
    await second.getByRole("button", { name: "Reject", exact: true }).focus();
    await owner.keyboard.press("Enter");
    await expect(card(owner).getByRole("status")).toHaveText("Request rejected. The account stays private.");
    await member.goto(preferences);
    await expect(card(member).getByRole("listitem").filter({ hasText: "Rejected" })).toBeVisible();

    // Asked a third time and approved: shared, with publishing by members still off.
    await memberAccount.getByRole("button", { name: "Ask an owner to share", exact: true }).click();
    await expect(memberAccount).toContainText("Waiting for an owner");
    await owner.goto(preferences);
    const third = card(owner).getByRole("listitem").filter({ hasText: "Waiting for an owner" });
    await expect(third).toContainText("Account Member");
    await captureVariant(owner, "social-account-share-owner-pending-desktop-light-en");
    const a11y = await new AxeBuilder({ page: owner }).include('[aria-labelledby="account-sharing-title"]').analyze();
    expect(a11y.violations).toEqual([]);
    await third.getByRole("button", { name: "Approve", exact: true }).click();
    const confirm = owner.getByRole("alertdialog");
    await expect(confirm).toContainText("Members can publish through it only once you allow them.");
    if (process.env.SAAS_SCREENSHOT_DIR)
      await owner.screenshot({
        path: `${process.env.SAAS_SCREENSHOT_DIR}/social-account-share-owner-confirm-desktop-light-en.png`,
        animations: "disabled",
      });
    await confirm.getByRole("button", { name: "Share", exact: true }).click();
    await expect(card(owner).getByRole("status")).toHaveText("The account is now shared.");
    await expect(card(owner)).toContainText("No requests are waiting.");
    expect(
      sql(`SELECT visibility || ' ' || members_can_publish FROM social_accounts WHERE workspace_id = '${workspace}'`),
    ).toBe("workspace false");

    await member.goto(preferences);
    await expect(memberAccount).toContainText("Shared with the workspace");
    await expect(memberAccount.getByRole("button")).toHaveCount(0);
    await expect(card(member).getByRole("listitem").filter({ hasText: "Shared" })).toHaveCount(2);
    const credential = sql(`SELECT credential FROM social_accounts WHERE workspace_id = '${workspace}'`);
    expect(credential.length).toBeGreaterThan(0);
    for (const page of [owner, member]) expect(await page.content()).not.toContain(credential);
    await captureVariant(member, "social-account-share-member-after-desktop-light-en");

    for (const [page, variant] of [
      [member, { name: "member-desktop-dark-es", width: 1280, height: 900, theme: "dark", language: "es" }],
      [owner, { name: "owner-mobile-dark-en", width: 390, height: 844, theme: "dark", language: "en" }],
      [member, { name: "member-mobile-light-es", width: 390, height: 844, theme: "light", language: "es" }],
    ]) {
      const english = await showVariant(page, variant, preferences);
      await expect(page.locator("html")).toHaveAttribute("data-theme-mode", variant.theme);
      await expect(
        page.getByRole("heading", { name: english ? "Channel accounts" : "Cuentas de canal", exact: true }),
      ).toBeVisible();
      await expect(card(page)).toContainText(english ? "Shared" : "Compartida");
      await captureVariant(page, `social-account-share-${variant.name}`);
    }
  } finally {
    await memberContext.close();
    await ownerContext.close();
  }
});

// Posts JSON to a Social route as the signed-in user and returns the HTTP status.
async function socialPost(page, path, data) {
  const csrf = (await page.context().cookies(base.origin)).find((cookie) => cookie.name === "XSRF-TOKEN");
  const response = await page.request.post(new URL(path, base).toString(), {
    headers: { Accept: "application/json", "X-XSRF-TOKEN": decodeURIComponent(csrf?.value ?? "") },
    data,
    maxRedirects: 0,
  });
  return response.status();
}

test("Social owners let members publish through a shared account, and turning it off stops them", async ({
  browser,
}) => {
  test.setTimeout(240_000);
  const ownerContext = await browser.newContext();
  const memberContext = await browser.newContext();
  const outsiderContext = await browser.newContext();
  try {
    const owner = await ownerContext.newPage();
    const member = await memberContext.newPage();
    const outsider = await outsiderContext.newPage();
    await enroll(owner, { name: "Switch Owner", email: "switch-owner@example.test" });
    const workspace = /\/workspaces\/([0-9a-f-]{36})/.exec(await makeWorkspace(owner, "Switch Space"))?.[1];
    expect(workspace).toBeDefined();
    await enroll(member, { name: "Switch Member", email: "switch-member@example.test" });
    sql(`INSERT INTO workspace_memberships(workspace_id, user_id, role)
         SELECT '${workspace}', id, 'member' FROM users WHERE email = 'switch-member@example.test'`);
    await enroll(outsider, { name: "Switch Outsider", email: "switch-outsider@example.test" });
    const preferences = `/w/${workspace}/publishing?view=preferences&network=linkedin`;
    const card = (page) => page.locator('[aria-labelledby="account-sharing-title"]');
    const sharedList = (page, name) => card(page).getByRole("list", { name, exact: true });

    // The owner connects and shares their own account; members may not publish through it yet.
    await owner.goto(preferences);
    await owner.getByRole("button", { name: "Connect simulator", exact: true }).click();
    await expect(owner.getByRole("button", { name: "Disconnect", exact: true })).toBeVisible();
    await card(owner).getByRole("button", { name: "Share with workspace", exact: true }).click();
    await owner.getByRole("alertdialog").getByRole("button", { name: "Share", exact: true }).click();
    await expect(card(owner).getByRole("status")).toHaveText("The account is now shared.");
    const account = sql(`SELECT id FROM social_accounts WHERE workspace_id = '${workspace}'`);
    expect(sql(`SELECT members_can_publish FROM social_accounts WHERE id = '${account}'`)).toBe("f");
    const toggle = sharedList(owner, "Shared accounts").getByRole("switch", {
      name: "Members can publish through LinkedIn account",
    });
    await expect(toggle).toHaveAttribute("aria-checked", "false");
    await captureVariant(owner, "social-members-switch-owner-before-desktop-light-en");

    // A member sees the rule but no switch, and the server refuses their post through the account.
    await member.goto(preferences);
    const seen = sharedList(member, "Shared accounts").getByRole("listitem").filter({ hasText: "LinkedIn account" });
    await expect(seen).toContainText("Only owners publish through it");
    await expect(seen.getByRole("switch")).toHaveCount(0);
    const schedule = (key) => ({
      request_key: key,
      action: "schedule",
      body: `Member post ${key}`,
      due: Math.floor(Date.now() / 1000) + 3600,
      zone: "UTC",
      driver: "simulated",
      expected_delivery_target: "simulated",
      account,
    });
    const posts = `/w/${workspace}/publishing/posts?network=linkedin`;
    expect(await socialPost(member, posts, schedule("switch-off-1"))).toBe(403);
    // Neither a member nor someone from another workspace can turn it on.
    const update = `/w/${workspace}/publishing/accounts/${account}`;
    expect(await socialPost(member, update, { members_can_publish: true })).toBe(403);
    expect(await socialPost(outsider, update, { members_can_publish: true })).toBe(404);
    expect(sql(`SELECT members_can_publish FROM social_accounts WHERE id = '${account}'`)).toBe("f");

    // The owner turns it on from the keyboard; the member may now schedule through it.
    await toggle.focus();
    await owner.keyboard.press("Space");
    await expect(card(owner).getByRole("status")).toHaveText("Members can now publish through LinkedIn account.");
    await expect(toggle).toHaveAttribute("aria-checked", "true");
    expect(sql(`SELECT members_can_publish FROM social_accounts WHERE id = '${account}'`)).toBe("t");
    await captureVariant(owner, "social-members-switch-owner-after-desktop-light-en");
    const a11y = await new AxeBuilder({ page: owner }).include('[aria-labelledby="account-sharing-title"]').analyze();
    expect(a11y.violations).toEqual([]);
    await member.goto(preferences);
    await expect(seen).toContainText("Members can publish through it");
    expect(await socialPost(member, posts, schedule("switch-on"))).toBe(200);

    // Turning it off again stops the member before scheduling; what they scheduled stops at the
    // worker's claim (covered by the Rust suite) and the page says so.
    await owner.goto(preferences);
    await toggle.click();
    await expect(card(owner).getByRole("status")).toHaveText(
      "Only owners can publish through LinkedIn account now. Posts members scheduled through it will not be sent.",
    );
    await expect(toggle).toHaveAttribute("aria-checked", "false");
    expect(await socialPost(member, posts, schedule("switch-off-2"))).toBe(403);
    await member.goto(preferences);
    await expect(seen).toContainText("Only owners publish through it");

    const credential = sql(`SELECT credential FROM social_accounts WHERE id = '${account}'`);
    expect(credential.length).toBeGreaterThan(0);
    for (const page of [owner, member]) expect(await page.content()).not.toContain(credential);

    for (const [page, variant] of [
      [owner, { name: "owner-desktop-dark-es", width: 1280, height: 900, theme: "dark", language: "es" }],
      [owner, { name: "owner-mobile-dark-en", width: 390, height: 844, theme: "dark", language: "en" }],
      [member, { name: "member-mobile-light-es", width: 390, height: 844, theme: "light", language: "es" }],
    ]) {
      const english = await showVariant(page, variant, preferences);
      await expect(page.locator("html")).toHaveAttribute("data-theme-mode", variant.theme);
      await expect(
        sharedList(page, english ? "Shared accounts" : "Cuentas compartidas").getByRole("listitem"),
      ).toHaveCount(1);
      await captureVariant(page, `social-members-switch-${variant.name}`);
    }
  } finally {
    await outsiderContext.close();
    await memberContext.close();
    await ownerContext.close();
  }
});

test("password recovery changes the credential and refuses a second use of the reset link", async ({
  page,
}) => {
  const email = "recovery@example.test";
  const newPassword = "second-smoke-password";
  await enroll(page, { name: "Recovery User", email });
  await signOut(page);
  await expect(page).toHaveURL(/\/login$/);

  const logStart = logOffsets();
  await page.getByRole("link", { name: "Forgot your password?" }).click();
  await expect(page.getByRole("heading", { name: "Reset your password" })).toBeVisible();
  await page.getByLabel("Email", { exact: true }).fill(email);
  await page.getByRole("button", { name: "Send reset link" }).click();
  await expect(page.getByText("If that email has an account", { exact: false })).toBeVisible();

  let resetLink;
  await expect
    .poll(
      () => {
        const log = logSince(logStart);
        const candidates =
          log.match(/http:\/\/127\.0\.0\.1:\d+\/reset-password\/[\w-]+\?email=[\w.%@+-]+/g) ?? [];
        resetLink = candidates.find((candidate) => {
          const url = new URL(candidate);
          return url.origin === base.origin && url.searchParams.get("email") === email;
        });
        return Boolean(resetLink);
      },
      { message: "Reset link appears in the local test mailer" },
    )
    .toBe(true);

  const submitPassword = async (value) => {
    await page.getByLabel("New password", { exact: true }).fill(value);
    await page.getByLabel("Confirm new password", { exact: true }).fill(value);
    await page.getByRole("button", { name: "Save new password" }).click();
  };
  await page.goto(resetLink);
  await submitPassword(newPassword);
  await expect(page).toHaveURL(/\/login$/);

  await page.goto(resetLink);
  await submitPassword("unauthorized-replay-password");
  await expect(page.getByRole("alert")).toContainText(/invalid|expired/i);

  await page.goto("/login");
  await page.getByLabel("Email", { exact: true }).fill(email);
  await page.getByLabel("Password", { exact: true }).fill(password);
  await page.getByRole("button", { name: "Sign in", exact: true }).click();
  await expect(page.getByRole("alert")).toContainText(/credentials/i);
  await expect(page.getByLabel("Email", { exact: true })).toHaveValue(email);
  await expect(page.getByLabel("Password", { exact: true })).toHaveValue("");
  await page.getByLabel("Password", { exact: true }).fill(newPassword);
  await page.getByRole("button", { name: "Sign in", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Overview", exact: true })).toBeVisible();
  await expect(page.locator('[data-workspace-tour="workspace"]')).toContainText(
    "Personal workspace",
  );
});

test("workspace overview shows empty states, real drafts, quick actions, and the tour", async ({
  page,
}) => {
  test.setTimeout(180_000);
  await enroll(page, { name: "Overview User", email: "overview@example.test" });
  await page.goto("/");

  await expect(page.getByRole("heading", { name: "Overview", exact: true })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Needs attention", exact: true })).toBeVisible();
  await expect(page.getByText("Nothing needs attention", { exact: true })).toBeVisible();
  await expect(page.getByText("No upcoming activity", { exact: true })).toBeVisible();
  await expect(page.getByText("No drafts yet", { exact: true })).toBeVisible();
  await expect(
    page.getByText("Performance data will appear when products have activity.", { exact: true }),
  ).toBeVisible();
  await expect(page.getByRole("link", { name: "Create social post" })).toHaveAttribute(
    "href",
    /\/publishing$/,
  );
  await expect(page.getByRole("link", { name: "Create newsletter" })).toHaveAttribute(
    "href",
    /\/newsletters$/,
  );
  await expect(page.getByRole("link", { name: "Create short link" })).toHaveAttribute(
    "href",
    /\/links$/,
  );
  await expect(page.getByRole("link", { name: "Open Margindrop" })).toHaveAttribute(
    "href",
    /\/feedback$/,
  );

  const audit = await new AxeBuilder({ page }).analyze();
  expect(audit.violations).toEqual([]);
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
  const saved = await page.request.post(
    new URL(`/w/${workspace}/publishing/posts`, base).toString(),
    {
      data: {
        request_key: "overview-e2e-draft",
        action: "save",
        body: "Draft shown on the Overview",
      },
      headers: {
        Accept: "application/json",
        "X-XSRF-TOKEN": decodeURIComponent(csrf?.value ?? ""),
      },
    },
  );
  expect(saved.ok()).toBe(true);

  await page.goto("/");
  const drafts = page
    .locator("article")
    .filter({ has: page.getByRole("heading", { name: "Continue working" }) });
  await expect(drafts.getByRole("link", { name: /Draft shown on the Overview/ })).toHaveAttribute(
    "href",
    `/w/${workspace}/publishing?network=linkedin`,
  );
  await verifyWorkspaceTour(page);
});

test("Social sections show every channel, whichever one was being looked at, on desktop and mobile", async ({
  page,
}) => {
  test.setTimeout(180_000);
  await enroll(page, { name: "Social Channel User", email: "social-channel@example.test" });
  const socialHref = await page
    .getByRole("navigation", { name: "Products" })
    .getByRole("link", { name: "Social", exact: true })
    .getAttribute("href");
  const workspace = /\/w\/([0-9a-f-]{36})\/publishing/.exec(socialHref ?? "")?.[1];
  expect(workspace).toBeDefined();

  const variants = [
    { name: "desktop-light-en", width: 1280, height: 900, theme: "light", language: "en" },
    { name: "desktop-dark-es", width: 1280, height: 900, theme: "dark", language: "es" },
    { name: "mobile-dark-en", width: 390, height: 844, theme: "dark", language: "en" },
    { name: "mobile-light-es", width: 390, height: 844, theme: "light", language: "es" },
  ];
  for (const variant of variants) {
    const english = variant.language === "en";
    await page.context().addCookies(
      ["language", "theme"].map((key) => ({
        name: `pt_${key}`,
        value: variant[key],
        url: base.origin,
      })),
    );
    await page.setViewportSize({ width: variant.width, height: variant.height });
    await page.goto(`/w/${workspace}/publishing?network=threads`);
    await expect(page.locator("html")).toHaveAttribute("lang", variant.language);
    await expect(page.locator("html")).toHaveAttribute("data-theme-mode", variant.theme);

    const queue = english ? "Queue" : "Cola";
    const navigation = page.getByRole("navigation", {
      name: english ? "Product navigation" : "Navegación del producto",
    });
    if (variant.width < 768) {
      await page.getByRole("button", { name: english ? "Toggle navigation" : "Alternar navegación" }).click();
    }
    // This server has not set Threads up, so the sidebar neither lists it nor offers to connect it.
    await expect(
      navigation.getByRole("button", { name: english ? "Connect Threads" : "Conectar Threads", exact: true }),
    ).toHaveCount(0);
    await navigation.getByRole("link", { name: queue, exact: true }).click();
    await expect(page).toHaveURL(new RegExp(`/w/${workspace}/publishing\\?view=queue$`));
    await expect(page.getByRole("heading", { name: queue, exact: true })).toBeVisible();
    if (variant.width < 768) {
      await page.getByRole("button", { name: english ? "Toggle navigation" : "Alternar navegación" }).click();
    }
    await expect(navigation.getByRole("link", { name: queue, exact: true })).toHaveAttribute("aria-current", "page");
    // This server has not set Threads up, so the sidebar neither lists it nor offers to connect it.
    await expect(
      navigation.getByRole("button", { name: english ? "Connect Threads" : "Conectar Threads", exact: true }),
    ).toHaveCount(0);
    if (process.env.SAAS_SCREENSHOT_DIR) {
      await page.screenshot({
        path: `${process.env.SAAS_SCREENSHOT_DIR}/social-channel-${variant.name}.png`,
      });
    }
  }
});

test("Social queue lists queued posts and open posting slots by day", async ({ page }) => {
  test.setTimeout(180_000);
  await enroll(page, { name: "Social Queue User", email: "social-queue@example.test" });
  const socialHref = await page
    .getByRole("navigation", { name: "Products" })
    .getByRole("link", { name: "Social", exact: true })
    .getAttribute("href");
  const workspace = /\/w\/([0-9a-f-]{36})\/publishing/.exec(socialHref ?? "")?.[1];
  expect(workspace).toBeDefined();
  const csrf = (await page.context().cookies(base.origin)).find((cookie) => cookie.name === "XSRF-TOKEN");
  const headers = { Accept: "application/json", "X-XSRF-TOKEN": decodeURIComponent(csrf?.value ?? "") };
  const endpoint = (path) => new URL(`/w/${workspace}/publishing/${path}?network=linkedin`, base).toString();

  const form = { time_zone: "UTC", enabled: "true" };
  for (let weekday = 1; weekday <= 7; weekday += 1) {
    form[`slots[${weekday - 1}][weekday]`] = String(weekday);
    form[`slots[${weekday - 1}][local_time]`] = "08:00";
  }
  const schedule = await page.request.post(endpoint("schedule"), { form, headers, maxRedirects: 0 });
  expect(schedule.status()).toBeLessThan(400);
  expect((await page.request.post(endpoint("connect"), { data: {}, headers })).ok()).toBe(true);
  const queued = await page.request.post(endpoint("posts"), {
    data: {
      request_key: "social-queue-post",
      action: "queue",
      body: "Queued for the next posting slot",
      driver: "simulated",
      expected_delivery_target: "simulated",
    },
    headers,
  });
  expect(queued.ok()).toBe(true);

  const variants = [
    { name: "desktop-light-en", width: 1280, height: 900, theme: "light", language: "en" },
    { name: "desktop-dark-es", width: 1280, height: 900, theme: "dark", language: "es" },
    { name: "mobile-dark-en", width: 390, height: 844, theme: "dark", language: "en" },
    { name: "mobile-light-es", width: 390, height: 844, theme: "light", language: "es" },
  ];
  for (const variant of variants) {
    const english = variant.language === "en";
    await page.context().addCookies(
      ["language", "theme"].map((key) => ({ name: `pt_${key}`, value: variant[key], url: base.origin })),
    );
    await page.setViewportSize({ width: variant.width, height: variant.height });
    await page.goto(`/w/${workspace}/publishing?view=queue&network=linkedin`);
    await expect(page.locator("html")).toHaveAttribute("data-theme-mode", variant.theme);

    const queue = page.getByRole("region", { name: english ? "Queue by day" : "Cola por día" });
    await expect(queue.getByRole("button", { name: /Queued for the next posting slot/ })).toBeVisible();
    const openSlots = queue.getByRole("button", {
      name: english ? /^New post for / : /^Nueva publicación para /,
    });
    expect(await openSlots.count()).toBeGreaterThan(5);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    if (process.env.SAAS_SCREENSHOT_DIR) {
      await page.screenshot({
        path: `${process.env.SAAS_SCREENSHOT_DIR}/social-queue-${variant.name}.png`,
        fullPage: true,
      });
    }

    await openSlots.first().click();
    const composer = page.getByRole("dialog");
    await expect(composer).toBeVisible();
    await expect(schedulePicker(composer, english)).toHaveAttribute(
      "data-value",
      /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}$/,
    );
    await chooseScheduleMode(page, "next", english);
    await expect(composer.getByText(english ? /^Next free slot: / : /^Próximo hueco libre: /)).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(composer).toHaveCount(0);
  }
});

test("Social composer counts characters like the server and previews the post", async ({ page }) => {
  test.setTimeout(120_000);
  await enroll(page, { name: "Social Composer User", email: "social-composer@example.test" });
  const socialHref = await page
    .getByRole("navigation", { name: "Products" })
    .getByRole("link", { name: "Social", exact: true })
    .getAttribute("href");
  const workspace = /\/w\/([0-9a-f-]{36})\/publishing/.exec(socialHref ?? "")?.[1];
  expect(workspace).toBeDefined();

  for (const variant of [
    { name: "desktop-light-en", width: 1280, height: 900, theme: "light", language: "en" },
    { name: "desktop-dark-es", width: 1280, height: 900, theme: "dark", language: "es" },
    { name: "mobile-dark-en", width: 390, height: 844, theme: "dark", language: "en" },
    { name: "mobile-light-es", width: 390, height: 844, theme: "light", language: "es" },
  ]) {
    const english = variant.language === "en";
    await page.context().addCookies(
      ["language", "theme"].map((key) => ({ name: `pt_${key}`, value: variant[key], url: base.origin })),
    );
    await page.setViewportSize({ width: variant.width, height: variant.height });
    await page.goto(`/w/${workspace}/publishing?view=drafts&network=threads`);
    await page.getByRole("button", { name: english ? "New post" : "Nueva publicación" }).first().click();
    const composer = page.getByRole("dialog");
    const text = composer.getByLabel(english ? "Post text" : "Texto");
    const save = composer.getByRole("button", { name: english ? "Save draft" : "Guardar borrador" });

    // 500 emoji are 1000 UTF-16 units but 500 characters for the server, so the draft is allowed.
    await text.fill("😀".repeat(500));
    await expect(composer.locator("#post-text-count")).toHaveText(/^500 \/ 500\s*$/);
    await expect(text).not.toHaveAttribute("aria-invalid", "true");
    await expect(save).toBeEnabled();

    await text.fill("😀".repeat(502));
    await expect(composer.locator("#post-text-count")).toContainText(
      english ? "2 characters over the Threads limit" : "2 caracteres por encima del límite de Threads",
    );
    await expect(text).toHaveAttribute("aria-invalid", "true");
    // Over-limit text still warns and marks the field invalid, while Save draft stays enabled for work-in-progress drafts.
    await expect(save).toBeEnabled();

    const draft = english ? "A short post for the preview" : "Una publicación corta para la vista previa";
    await text.fill(draft);
    await expect(save).toBeEnabled();
    const preview = composer.getByRole("region", { name: english ? "Preview on Threads" : "Vista previa en Threads" });
    const mobile = variant.width < 1024;
    if (mobile) {
      await expect(preview).toBeHidden();
      const previewPanel = composer.getByRole("button", { name: english ? "Preview" : "Vista previa", exact: true });
      await previewPanel.click();
      await expect(previewPanel).toHaveAttribute("aria-pressed", "true");
      await expect(
        composer.getByRole("button", { name: english ? "Edit" : "Editar", exact: true }),
      ).toHaveAttribute("aria-pressed", "false");
      await expect(text).toBeHidden();
    }
    await expect(preview).toBeVisible();
    await expect(preview).toContainText(draft);
    await expect(save).toBeVisible();
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    const box = await composer.boundingBox();
    expect(box && box.x >= 0 && box.x + box.width <= variant.width).toBe(true);
    if (process.env.SAAS_SCREENSHOT_DIR) {
      await page.mouse.move(0, 0);
      await page.screenshot({
        path: `${process.env.SAAS_SCREENSHOT_DIR}/social-composer-${variant.name}.png`,
        animations: "disabled",
      });
    }
    await page.keyboard.press("Escape");
    await expect(composer).toHaveCount(0);
  }
});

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
  // Save draft turns enabled now; let its fade finish before checking contrast.
  const saveDraft = composer.getByRole("button", { name: "Save draft", exact: true });
  await expect(saveDraft).toBeEnabled();
  await expect(saveDraft).toHaveCSS("opacity", "1");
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

test("Social post lists show their counts and keep the channel", async ({ page }) => {
  test.setTimeout(150_000);
  const { workspace, send, idea } = await startSocial(page, { name: "Social Lists User", email: "social-lists@example.test" });
  // The only slot is three days ahead (Monday is 1), so the queued post cannot fall due mid-test.
  const weekday = ((new Date().getUTCDay() + 3) % 7) || 7;
  const form = { time_zone: "UTC", enabled: "true", "slots[0][weekday]": String(weekday), "slots[0][local_time]": "08:00" };
  await send("schedule", { form });
  await send("connect", { data: {} });
  for (const [key, action] of [
    ["list-draft-a", "save"],
    ["list-draft-b", "save"],
    ["list-queued", "queue"],
  ]) {
    const data = { request_key: key, action, body: `Post ${key}`, driver: "simulated", expected_delivery_target: "simulated" };
    await send("posts", { data });
  }
  await idea({ request_key: "list-idea", title: "Post list-idea", body: "" });

  for (const variant of socialVariants) {
    const english = await showVariant(page, variant, `/w/${workspace}/publishing?view=drafts&network=linkedin`);
    const lists = page.getByRole("navigation", { name: english ? "Post lists" : "Listas de publicaciones" });
    const tab = (en, es) => lists.getByRole("link", { name: new RegExp(`^${english ? en : es} \\d+$`) });
    await expect(tab("Queue", "Cola")).toHaveText(/1$/);
    await expect(tab("Drafts", "Borradores")).toHaveText(/2$/);
    await expect(tab("Sent", "Enviadas")).toHaveText(/0$/);
    await expect(tab("Needs attention", "Por revisar")).toHaveText(/0$/);
    await expect(tab("All posts", "Todas")).toHaveText(/3$/);
    await expect(tab("Drafts", "Borradores")).toHaveAttribute("aria-current", "page");
    // Ideas live on the Ideas board, so no tab counts or lists them.
    await expect(page.getByRole("button", { name: /Post list-idea/ })).toHaveCount(0);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    await captureVariant(page, `social-lists-${variant.name}`);

    await tab("Queue", "Cola").click();
    await expect(page).toHaveURL(/view=queue&network=linkedin$/);
    await expect(tab("Queue", "Cola")).toHaveAttribute("aria-current", "page");
    await expect(page.getByRole("button", { name: /Post list-queued/ })).toBeVisible();

    await tab("Needs attention", "Por revisar").click();
    await expect(page).toHaveURL(/view=attention&network=linkedin$/);
    await expect(tab("Needs attention", "Por revisar")).toHaveAttribute("aria-current", "page");
    await expect(
      page.getByRole("heading", { name: english ? "Nothing needs attention" : "Nada por revisar" }),
    ).toBeVisible();
  }
});

test("Social week calendar takes drafts for a drafts-only channel, closes past hours, and keeps the current hour open while it has time", async ({
  browser,
}) => {
  test.setTimeout(120_000);
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, timezoneId: "UTC" });
  try {
    const page = await context.newPage();
    await enroll(page, { name: "Social Week User", email: "social-week@example.test" });
    const socialHref = await page
      .getByRole("navigation", { name: "Products" })
      .getByRole("link", { name: "Social", exact: true })
      .getAttribute("href");
    const workspace = /\/w\/([0-9a-f-]{36})\/publishing/.exec(socialHref ?? "")?.[1];
    expect(workspace).toBeDefined();
    // Nothing connected, but Threads takes drafts here: the calendar stays open for them. With no channel
    // at all it locks; the WireMock journey covers that. The filter stays so LinkedIn can be left.
    await page.goto(`/w/${workspace}/publishing?view=week&network=linkedin`);
    await expect(page.locator("[data-calendar-slot]").first()).toBeVisible();
    await expect(page.getByText("Connect a channel to plan posts on the calendar.")).toHaveCount(0);
    await expect(page.locator("[data-calendar-slot]:not([disabled])").first()).toBeVisible();
    await expect(page.getByRole("group", { name: "Channel filter" })).toBeVisible();

    await page.goto(`/w/${workspace}/publishing?network=linkedin`);
    await page.getByRole("button", { name: "Connect simulator", exact: true }).click();
    await expect(page.getByRole("button", { name: "Disconnect", exact: true })).toBeVisible();

    // Wednesday 19:58: the 19:00 hour has no quarter left with five minutes' notice, 20:00 does.
    await page.clock.setFixedTime(new Date("2027-01-06T19:58:00Z"));
    await page.goto(`/w/${workspace}/publishing?view=week&network=linkedin`);
    const slot = (key) => page.locator(`[data-calendar-slot="${key}"]`);
    await expect(slot("2027-01-05-10")).toBeDisabled();
    await expect(slot("2027-01-06-19")).toBeDisabled();
    await expect(slot("2027-01-06-20")).toBeEnabled();
    await expect(slot("2027-01-06-20")).toHaveAccessibleName(/ at 8:15 PM: New$/);

    await slot("2027-01-06-20").hover();
    await expect(slot("2027-01-06-20").getByText("New", { exact: true })).toBeVisible();
    await slot("2027-01-06-20").click();
    const composer = page.getByRole("dialog");
    await expect(schedulePicker(composer, true)).toHaveAttribute("data-value", "2027-01-06T20:15");
  } finally {
    await context.close();
  }
});

test("Social channel settings list connected accounts, and the sidebar connects and opens them", async ({ page }) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1280, height: 900 });
  await enroll(page, { name: "Social Channels User", email: "social-channels@example.test" });
  const socialHref = await page
    .getByRole("navigation", { name: "Products" })
    .getByRole("link", { name: "Social", exact: true })
    .getAttribute("href");
  const workspace = /\/w\/([0-9a-f-]{36})\/publishing/.exec(socialHref ?? "")?.[1];
  expect(workspace).toBeDefined();
  await page.goto(`/w/${workspace}/publishing?view=channels&network=linkedin`);

  const settings = page.locator('[aria-labelledby="channel-settings-title"]');
  const sidebar = page.getByRole("navigation", { name: "Product navigation" });
  await expect(settings).toContainText("No channels connected");
  await expect(settings.getByRole("button", { name: "Connect LinkedIn", exact: true })).toBeVisible();
  await expect(sidebar.getByRole("link", { name: "Channel settings", exact: true })).toHaveAttribute(
    "href",
    `/w/${workspace}/publishing?view=channels`,
  );

  // The sidebar connects straight away; the page then lists the profile and the sidebar shows it.
  await sidebar.getByRole("button", { name: "Connect LinkedIn", exact: true }).click();
  await expect(settings).toContainText("1 channel connected");
  await expect(settings).toContainText("LinkedIn profile");
  await expect(sidebar.getByRole("link", { name: /\(LinkedIn\)$/ })).toBeVisible();
  await expect(sidebar.getByRole("button", { name: "Connect LinkedIn", exact: true })).toHaveCount(0);
  expect((await new AxeBuilder({ page }).include('[aria-labelledby="channel-settings-title"]').analyze()).violations).toEqual([]);

  await settings.getByRole("button", { name: /^More actions for / }).click();
  await page.getByRole("menuitem", { name: "Disconnect", exact: true }).click();
  const disconnectConfirm = page.getByRole("alertdialog");
  await expect(disconnectConfirm).toContainText("Disconnect LinkedIn?");
  await disconnectConfirm.getByRole("button", { name: "Disconnect", exact: true }).click();
  await expect(disconnectConfirm).toHaveCount(0);
  await expect(settings).toContainText("No channels connected");
});

test.describe("Social month calendar", () => {
  // The calendar groups posts by the browser's time zone, so the fixture times and the page agree.
  test.use({ timezoneId: "UTC" });

  test("folds busy days and counts drafts without a date", async ({ page }) => {
    test.setTimeout(150_000);
    const { workspace, send, idea } = await startSocial(page, {
      name: "Social Calendar User",
      email: "social-calendar@example.test",
    });
    await send("connect", { data: {} });
    const tomorrow = new Date();
    tomorrow.setUTCDate(tomorrow.getUTCDate() + 1);
    tomorrow.setUTCHours(10, 0, 0, 0);
    // Five posts in the same hour: the month shows three, the week's hour shows two.
    for (let index = 1; index <= 5; index += 1) {
      const due = tomorrow.getTime() / 1000 + index * 600;
      const data = { request_key: `busy-day-${index}`, action: "schedule", body: `Busy day post ${index}`, due };
      await send("posts", { data: { ...data, zone: "UTC", driver: "simulated", expected_delivery_target: "simulated" } });
    }
    await send("posts", { data: { request_key: "undated-draft", action: "save", body: "Draft waiting for a time" } });
    await idea({ request_key: "undated-idea", title: "Idea without a time", body: "" });

    const wide = { name: "wide-dark-en", width: 1600, height: 900, theme: "dark", language: "en" };
    for (const variant of [...socialVariants, wide]) {
      const english = await showVariant(page, variant, `/w/${workspace}/publishing?view=month&network=linkedin`);
      const busy = page.getByRole("button", { name: /Busy day post/ });
      await expect(busy).toHaveCount(3);
      // The button's name starts with its visible text, so speech input can reach it.
      const more = page.getByRole("button", {
        name: english ? /^\+2 more posts on .*; open the week$/ : /^\+2 más publicaciones el .*; abrir la semana$/,
      });
      await expect(more).toContainText(english ? "+2 more" : "+2 más");
      // Ideas are not drafts: only the draft is counted, and the calendar links to Drafts for it.
      await expect(page.getByText(english ? "1 draft without a date." : "1 borrador sin fecha.")).toBeVisible();
      await expect(page.getByRole("button", { name: english ? "Open Drafts" : "Abrir Borradores" })).toBeVisible();
      expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
      await captureVariant(page, `social-calendar-${variant.name}`);

      await more.click();
      // The week opens with its window, so the calendar never waits for a second request.
      await expect(page).toHaveURL(/view=week&network=linkedin&from=\d+&to=\d+&zone=/);
      // A crowded hour shows one post and the link to the rest, so nothing spills into the next hour.
      await expect(busy).toHaveCount(1);
      const hourMore = page.getByRole("button", {
        name: english ? /^\+4 more scheduled posts$/ : /^\+4 publicaciones programadas más$/,
      });
      await expect(hourMore).toHaveAttribute("aria-expanded", "false");
      await hourMore.click();
      await expect(busy).toHaveCount(5);
      const fewer = page.getByRole("button", { name: english ? "Show fewer" : "Mostrar menos" });
      await expect(fewer).toHaveAttribute("aria-expanded", "true");
      await busy.first().evaluate((entry) => entry.scrollIntoView({ block: "center" }));
      await captureVariant(page, `social-week-expanded-${variant.name}`);
      // A scheduled post opens beside itself; Edit takes it to the composer.
      await busy.nth(4).click();
      const details = page.getByRole("dialog", { name: english ? /^Post by / : /^Publicación de / });
      await expect(details).toContainText("Busy day post 5");
      await details.getByRole("button", { name: english ? "Edit post" : "Editar publicación" }).click();
      await expect(page.getByRole("dialog").getByLabel(english ? "Post text" : "Texto")).toHaveValue("Busy day post 5");
      await page.keyboard.press("Escape");

      // The calendar sends undated drafts to Drafts, where they open as before.
      await page.goto(`/w/${workspace}/publishing?view=month&network=linkedin`);
      await page.getByRole("button", { name: english ? "Open Drafts" : "Abrir Borradores" }).click();
      await expect(page).toHaveURL(/view=drafts/);
      await page.getByRole("button", { name: /Draft waiting for a time/ }).click();
      await expect(page.getByRole("dialog").getByLabel(english ? "Post text" : "Texto")).toHaveValue(
        "Draft waiting for a time",
      );
      await page.keyboard.press("Escape");
    }
  });
});

test.describe("Social long channels", () => {
  test.use({ timezoneId: "UTC" });

  test("lists page by cursor with exact counts, and the calendar counts dense days without loading them", async ({
    browser,
  }) => {
    test.setTimeout(420_000);
    const ownerContext = await browser.newContext();
    const memberContext = await browser.newContext();
    const outsiderContext = await browser.newContext();
    try {
      const owner = await ownerContext.newPage();
      const member = await memberContext.newPage();
      const outsider = await outsiderContext.newPage();
      const { workspace } = await startSocial(owner, { name: "Long Owner", email: "long-owner@example.test" });
      await enroll(member, { name: "Long Member", email: "long-member@example.test" });
      await enroll(outsider, { name: "Long Outsider", email: "long-outsider@example.test" });
      sql(`INSERT INTO workspace_memberships(workspace_id, user_id, role)
           SELECT '${workspace}', id, 'member' FROM users WHERE email = 'long-member@example.test'`);
      const author = `(SELECT id FROM users WHERE email = 'long-owner@example.test')`;
      // 106 shared undated drafts, 3 of the owner's private legacy failures, 60 posts on one day
      // (one of them already sent) and one post just after midnight on Madrid's 2027 DST day.
      const insert = (key, count, visibility) =>
        sql(`INSERT INTO posts(workspace_id,user_id,request_key,body,network,visibility,created_by)
             SELECT '${workspace}', ${author}, '${key}'||g, 'Long ${key} '||lpad(g::text,3,'0'), 'linkedin', '${visibility}', ${author}
             FROM generate_series(1,${count}) g`);
      insert("draft-", 106, "workspace");
      insert("private-", 3, "private");
      insert("dense-", 60, "workspace");
      insert("dst-", 1, "workspace");
      // Keep `day` inside the current UTC Sunday–Saturday week so the default Calendar link
      // (which opens the current week with no explicit window) always includes the dense day.
      const day = new Date();
      day.setUTCDate(day.getUTCDate() + Math.min(2, 6 - day.getUTCDay()));
      day.setUTCHours(6, 0, 0, 0);
      const dense = day.getTime() / 1000;
      const dst = Date.UTC(2027, 2, 27, 23, 30) / 1000; // 00:30 on Sunday 28 March in Madrid
      sql(`WITH slots AS (
             SELECT id,
                    request_key,
                    CASE WHEN request_key LIKE 'dense-%' THEN ${dense} + (row_number() OVER (PARTITION BY request_key LIKE 'dense-%' ORDER BY id))::bigint * 600
                         WHEN request_key LIKE 'dst-%' THEN ${dst} END AS due_at
             FROM posts WHERE workspace_id = '${workspace}'
           )
           INSERT INTO publications(post_id,state,due_at,zone)
           SELECT id,
                  CASE WHEN request_key LIKE 'private-%' THEN 'failed'
                       WHEN request_key = 'dense-60'
                            OR (request_key LIKE 'dense-%' AND due_at <= EXTRACT(EPOCH FROM now())) THEN 'published'
                       WHEN request_key LIKE 'dense-%' OR request_key LIKE 'dst-%' THEN 'scheduled' ELSE 'draft' END,
                  due_at,
                  'UTC'
           FROM slots`);

      const drafts = `/w/${workspace}/publishing?view=drafts&network=linkedin`;
      const lists = (page, english) => page.getByRole("navigation", { name: english ? "Post lists" : "Listas de publicaciones" });
      const tab = (page, english, en, es) =>
        lists(page, english).getByRole("link", { name: new RegExp(`^${english ? en : es} \\d+$`) });
      const rows = (page) => page.getByRole("button", { name: /^Long draft-/ });
      const pages = (page, english) => page.getByRole("navigation", { name: english ? "Post pages" : "Páginas de publicaciones" });
      const previous = (page) => pages(page, true).getByRole("button", { name: "Previous page" });
      const next = (page) => pages(page, true).getByRole("button", { name: "Next page" });

      // The owner pages through the drafts: three pages, exact tab counts, never the whole list.
      let english = await showVariant(owner, socialVariants[0], drafts);
      await expect(tab(owner, english, "Drafts", "Borradores")).toHaveText(/106$/);
      await expect(tab(owner, english, "Needs attention", "Por revisar")).toHaveText(/3$/);
      await expect(rows(owner)).toHaveCount(50);
      await expect(rows(owner).first()).toContainText("Long draft- 106");
      await expect(pages(owner, english)).toContainText("Showing 50 of 106 posts");
      await expect(previous(owner)).toBeDisabled();
      expect((await new AxeBuilder({ page: owner }).include('nav[aria-label="Post pages"]').analyze()).violations).toEqual([]);
      // Every page URL names one cursor, so it stays the same length however deep the reader goes.
      const cursorOf = (url) => {
        const params = new URL(url).searchParams;
        expect(params.has("trail")).toBe(false);
        expect([params.has("after"), params.has("before")].filter(Boolean)).toHaveLength(1);
        return params.get("after") ?? params.get("before");
      };
      await next(owner).focus();
      await owner.keyboard.press("Enter");
      await expect(owner).toHaveURL(/after=/);
      await expect(rows(owner).first()).toContainText("Long draft- 056");
      const second = owner.url();
      cursorOf(second);
      await expect(previous(owner)).toBeEnabled();

      // A failed request keeps the page, and the same button then works.
      const toThird = (url) => url.searchParams.has("after") && url.href !== second;
      await owner.route(toThird, (route) => route.abort());
      await next(owner).click();
      await expect(next(owner)).toBeEnabled();
      await expect(rows(owner).first()).toContainText("Long draft- 056");
      expect(owner.url()).toBe(second);
      await owner.unroute(toThird);
      // A double click while the page loads moves one page, not two.
      await owner.route(toThird, async (route) => {
        await new Promise((resolve) => setTimeout(resolve, 800));
        await route.continue();
      });
      await next(owner).dblclick();
      await expect(rows(owner)).toHaveCount(6);
      await expect(rows(owner).last()).toContainText("Long draft- 001");
      await expect(next(owner)).toBeDisabled();
      await owner.unroute(toThird);
      const third = owner.url();
      cursorOf(third);
      expect(third.length).toBe(second.length);

      // A reload, the browser's back button and a shared link all keep the page and its way back.
      await owner.reload();
      await expect(rows(owner).last()).toContainText("Long draft- 001");
      await previous(owner).click();
      await expect(owner).toHaveURL(/before=/);
      await expect(rows(owner).first()).toContainText("Long draft- 056");
      await expect(rows(owner)).toHaveCount(50);
      cursorOf(owner.url());
      await owner.goBack();
      await expect(rows(owner).last()).toContainText("Long draft- 001");
      const shared = await ownerContext.newPage();
      await shared.goto(third);
      await expect(rows(shared)).toHaveCount(6);
      await previous(shared).click();
      await expect(rows(shared).first()).toContainText("Long draft- 056");
      await previous(shared).click();
      await expect(rows(shared).first()).toContainText("Long draft- 106");
      await expect(rows(shared)).toHaveCount(50);
      await expect(previous(shared)).toBeDisabled();
      await shared.close();
      // Another list starts again at its first page.
      await tab(owner, english, "All posts", "Todas").click();
      await expect(owner).not.toHaveURL(/after=/);
      await expect(tab(owner, english, "All posts", "Todas")).toHaveText(/170$/);
      await expect(owner.getByRole("button", { name: /^Long / })).toHaveCount(50);

      // The member sees the shared rows and counts, never the owner's private failures.
      english = await showVariant(member, socialVariants[1], drafts);
      await expect(tab(member, english, "Drafts", "Borradores")).toHaveText(/106$/);
      await expect(tab(member, english, "Needs attention", "Por revisar")).toHaveText(/0$/);
      await expect(member.getByRole("button", { name: /^Long private-/ })).toHaveCount(0);
      await captureVariant(member, "social-long-list-member-desktop-dark-es");
      // Someone from another workspace reaches neither the page nor its posts.
      const response = await outsider.goto(`/w/${workspace}/publishing?view=drafts&network=linkedin`);
      expect(response?.status()).toBe(404);

      for (const variant of socialVariants) {
        english = await showVariant(owner, variant, drafts);
        await expect(rows(owner)).toHaveCount(50);
        await captureVariant(owner, `social-long-list-${variant.name}`);

        // The month shows three posts of the dense day and counts the other 57 exactly.
        english = await showVariant(owner, variant, `/w/${workspace}/publishing?view=month&network=linkedin`);
        await showMonthOf(owner, day, english);
        await expect(owner.getByRole("button", { name: /Long dense-/ })).toHaveCount(3);
        const more = owner.getByRole("button", {
          name: english ? /^\+57 more posts on .*; open the week$/ : /^\+57 más publicaciones el .*; abrir la semana$/,
        });
        await expect(more).toBeVisible();
        await expect(owner.getByText(english ? "106 drafts without a date." : "106 borradores sin fecha.")).toBeVisible();
        expect(await owner.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
        const month = owner.getByRole("region", { name: english ? "Monthly publishing calendar" : "Calendario mensual de publicaciones" });
        await month.evaluate((element) => element.setAttribute("data-axe", "month"));
        expect((await new AxeBuilder({ page: owner }).include('[data-axe="month"]').analyze()).violations).toEqual([]);
        await captureVariant(owner, `social-long-month-${variant.name}`);

        // The week lists the first 50 of the dense day, says how many it left out, and links to
        // the list that holds every post, sent ones included.
        await more.click();
        await expect(
          owner.getByText(english ? /showing the first 50 of 60 posts\.$/ : /se muestran las primeras 50 de 60 publicaciones\.$/),
        ).toBeVisible();
        const week = owner.getByRole("region", { name: english ? "Weekly publishing calendar" : "Calendario semanal de publicaciones" });
        // Each hour shows a few posts and folds the rest behind "+N more".
        await expect(week.getByRole("button", { name: /Long dense-/ }).first()).toBeVisible();
        // Checked while a post is hovered, so its hover colours are checked too.
        await week.getByRole("button", { name: /Long dense-/ }).first().hover();
        await week.evaluate((element) => element.setAttribute("data-axe", "week"));
        expect((await new AxeBuilder({ page: owner }).include('[data-axe="week"]').analyze()).violations).toEqual([]);
        await captureVariant(owner, `social-long-week-${variant.name}`);
      }

      // Switching between week and month, or following the sidebar link that names no window,
      // never leaves the calendar empty.
      await showVariant(owner, socialVariants[0], `/w/${workspace}/publishing?view=month&network=linkedin`);
      await showMonthOf(owner, day, true);
      await owner.getByRole("button", { name: /^\+57 more posts on/ }).click();
      await expect(owner.getByRole("button", { name: /Long dense-/ }).first()).toBeVisible();
      await owner.getByRole("navigation", { name: "Product navigation" }).getByRole("link", { name: "Calendar", exact: true }).click();
      await expect(owner).toHaveURL(/from=\d+&to=\d+/);
      await expect(owner.getByRole("button", { name: /Long dense-/ }).first()).toBeVisible();
      await owner.getByRole("button", { name: "Month", exact: true }).click();
      await expect(owner).toHaveURL(/view=month/);
      await showMonthOf(owner, day, true);
      await expect(owner.getByRole("button", { name: /Long dense-/ })).toHaveCount(3);
      // The month asks for its window after moving; open the week once that answer is in.
      await owner.waitForLoadState("networkidle");
      await owner.getByRole("button", { name: /^\+57 more posts on/ }).click();
      await expect(owner).toHaveURL(/view=week/);
      await owner.getByRole("button", { name: "Open All posts to see every post, page by page" }).click();
      await expect(owner).toHaveURL(/view=list/);
      await expect(tab(owner, true, "All posts", "Todas")).toHaveText(/170$/);

      // In Madrid, a post at 00:30 on the night the clocks go forward sits on Sunday 28 March,
      // not on the Saturday it is in UTC.
      await showVariant(owner, socialVariants[0], `/w/${workspace}/publishing?view=month&network=linkedin`);
      await owner.getByRole("combobox", { name: "Time zone" }).selectOption("Europe/Madrid");
      // One month at a time: each click waits for the label to move, so none is skipped.
      for (let step = 0; step < 24; step++) {
        const shown = await owner.getByTestId("calendar-period").innerText();
        if (shown.includes("March 2027")) break;
        await owner.getByRole("button", { name: "Next" }).click();
        await expect(owner.getByTestId("calendar-period")).not.toHaveText(shown);
      }
      await expect(owner.getByTestId("calendar-period")).toHaveText("March 2027");
      await expect(owner.getByRole("button", { name: /^Sunday, March 28, 2027, 00:30 .*Long dst- 001/ })).toBeVisible();
      await owner.getByRole("combobox", { name: "Time zone" }).selectOption("UTC");
      await expect(owner.getByRole("button", { name: /^Saturday, March 27, 2027, 23:30 .*Long dst- 001/ })).toBeVisible();
    } finally {
      await outsiderContext.close();
      await memberContext.close();
      await ownerContext.close();
    }
  });
});

test("Social Drafts and Media Library show their own workspace content, and ideas go to the Ideas board", async ({
  page,
}) => {
  test.setTimeout(180_000);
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
  await expect(page.getByText("Posts in queue", { exact: true }).locator("xpath=..")).toContainText(
    "1",
  );
  await expect(
    page.getByRole("heading", { name: "Engagement data unavailable", exact: true }),
  ).toHaveCount(0);

  await productNavigation.getByRole("link", { name: "Reports", exact: true }).click();
  await expect(page).toHaveURL(/view=reports/);
  await expect(page.getByRole("heading", { name: "Reports", exact: true })).toBeVisible();
  await expect(page.getByRole("row").filter({ hasText: "Scheduled" })).toContainText("1");
});

test("Newsletters selects a publication and keeps its public signup form scoped", async ({
  page,
}) => {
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

  await selector.selectOption(mainPublicationId ?? "");
  await expect(selector).toHaveValue(mainPublicationId);
  await expect(page).toHaveURL(new RegExp(`publicationId=${mainPublicationId}`));
  await productNavigation.getByRole("link", { name: "Drafts", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Drafts", exact: true })).toBeVisible();
  await expect(page.getByText("Signals draft", { exact: true })).toHaveCount(0);
});

async function newsletterWorkspace(page, user) {
  await enroll(page, user);
  const href = await page
    .getByRole("navigation", { name: "Products" })
    .getByRole("link", { name: "Newsletters", exact: true })
    .getAttribute("href");
  const workspace = /\/w\/([0-9a-f-]{36})\/newsletters/.exec(href ?? "")?.[1];
  expect(workspace).toBeDefined();
  return workspace;
}

// Seals an unsubscribe link the way the server does (AES-256-CBC with an HMAC, under this run's
// throwaway APP_KEY), so the browser can open a real link without any send leaving the machine.
function unsubscribeToken(grant) {
  const key = Buffer.from(process.env.APP_KEY.replace(/^base64:/, ""), "base64");
  const iv = randomBytes(16);
  const cipher = createCipheriv("aes-256-cbc", key, iv);
  const value = Buffer.concat([cipher.update(JSON.stringify(grant)), cipher.final()]).toString("base64");
  const ivText = iv.toString("base64");
  const mac = createHmac("sha256", key).update(ivText).update(value).digest("hex");
  const payload = Buffer.from(JSON.stringify({ iv: ivText, value, mac, tag: "" })).toString("base64");
  return Buffer.from(payload).toString("base64url");
}

// The smoke process deliberately refuses newsletter sends in local mode. Only read an exact
// synthetic confirmation from its disposable database, using the run's throwaway APP_KEY.
function smokeConfirmationToken(encrypted, digest) {
  const key = Buffer.from(process.env.APP_KEY.replace(/^base64:/, ""), "base64");
  const { iv, value, mac } = JSON.parse(Buffer.from(encrypted, "base64").toString("utf8"));
  expect(createHmac("sha256", key).update(iv).update(value).digest("hex") === mac).toBe(true);
  const decipher = createDecipheriv("aes-256-cbc", key, Buffer.from(iv, "base64"));
  const token = JSON.parse(Buffer.concat([decipher.update(Buffer.from(value, "base64")), decipher.final()]).toString("utf8"));
  expect(/^[0-9a-f]{64}$/.test(token)).toBe(true);
  expect(createHash("sha256").update(token).digest("hex") === digest).toBe(true);
  return token;
}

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
  let releaseTemplate;
  const resetTemplateGate = () => {
    let markInFlight;
    templateInFlight = new Promise((resolve) => {
      markInFlight = resolve;
    });
    const gate = new Promise((resolve) => {
      releaseTemplate = resolve;
    });
    return { markInFlight, gate };
  };
  let templateGate = resetTemplateGate();
  const templatePattern = new RegExp(`/w/${workspace}/newsletters/templates/[0-9a-f-]{36}(\\?|$)`);
  await page.route(templatePattern, async (route) => {
    const current = templateGate;
    const response = await route.fetch();
    current.markInFlight();
    await current.gate;
    await route.fulfill({ response });
  });

  await page.getByRole("button", { name: "Use template", exact: true }).click();
  await templateInFlight;
  await products.getByRole("link", { name: "Links", exact: true }).click();
  await expect(page).toHaveURL(new RegExp(`/w/${workspace}/links`));
  releaseTemplate();
  await page.waitForTimeout(300);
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
  await page.waitForTimeout(300);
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
  let releaseCampaign;
  const campaignGate = new Promise((resolve) => {
    releaseCampaign = resolve;
  });
  const campaignPattern = new RegExp(`/w/${workspace}/newsletters/campaigns/[0-9a-f-]{36}/content(\\?|$)`);
  await page.route(campaignPattern, async (route) => {
    const response = await route.fetch();
    markCampaignInFlight();
    await campaignGate;
    await route.fulfill({ response });
  });

  await page.getByRole("button", { name: /Delayed draft/ }).click();
  await campaignInFlight;
  await page.goBack();
  await expect(page).toHaveURL(new RegExp(`publicationId=${secondPublication}.*tab=drafts`));
  releaseCampaign();
  await page.waitForTimeout(300);
  await expect(page).toHaveURL(new RegExp(`publicationId=${secondPublication}.*tab=drafts`));
  await expect(page.getByRole("heading", { name: "New draft", exact: true })).toBeVisible();
  await expect(page.getByLabel("Subject", { exact: true })).toHaveValue("");
  await expect(page.getByLabel("Content", { exact: true })).toHaveValue("");
  await expect(page.getByRole("alert")).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Save draft", exact: true })).toBeEnabled();
  await page.unroute(campaignPattern);
});

test("Newsletters open one issue's detail page from its list, the dashboard and a direct link", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  const workspace = await newsletterWorkspace(page, {
    name: "Newsletter Detail User",
    email: "newsletter-detail@example.test",
  });
  await page.goto(`/w/${workspace}/newsletters?tab=drafts`);
  await page.getByLabel("Subject", { exact: true }).fill("Synthetic detail draft");
  await page.getByLabel("Content", { exact: true }).fill("First synthetic line.\nSecond synthetic line.");
  await page.getByRole("button", { name: "Save draft", exact: true }).click();
  await expect(page.getByRole("button", { name: /Synthetic detail draft/ })).toHaveCount(1);

  await page.getByRole("link", { name: "Details: Synthetic detail draft", exact: true }).click();
  await expect(page).toHaveURL(new RegExp(`/w/${workspace}/newsletters/campaigns/[0-9a-f-]{36}$`));
  const detailUrl = page.url();
  await expect(page.getByRole("heading", { level: 1, name: "Synthetic detail draft" })).toBeVisible();
  await expect(page.getByText("First synthetic line.\nSecond synthetic line.")).toBeVisible();
  await expect(page.getByText("Draft", { exact: true })).toBeVisible();
  await expect(page.getByText(/^Not sent\./)).toBeVisible();
  const audit = await new AxeBuilder({ page }).analyze();
  expect(audit.violations).toEqual([]);
  await captureVariant(page, "newsletters-issue-detail-desktop-light-en");

  // The breadcrumb returns to the list the issue belongs to.
  await page.getByRole("navigation", { name: "breadcrumb" }).getByRole("link", { name: "Drafts", exact: true }).click();
  await expect(page).toHaveURL(/tab=drafts/);
  await expect(page.getByRole("button", { name: /Synthetic detail draft/ })).toHaveCount(1);

  // Details waits while a save is in flight, so the save's result is never dropped.
  await page.getByLabel("Subject", { exact: true }).fill("Synthetic second draft");
  await page.getByLabel("Content", { exact: true }).fill("Saved while Details is clicked.");
  let releaseSave;
  const saveHeld = new Promise((resolve) => (releaseSave = resolve));
  await page.route(/\/newsletters\/campaigns(\?|$)/, async (route) => {
    if (route.request().method() === "POST") await saveHeld;
    await route.continue();
  });
  await page.getByRole("button", { name: "Save draft", exact: true }).click();
  const details = page.getByRole("link", { name: "Details: Synthetic detail draft", exact: true });
  await expect(details).toHaveAttribute("aria-disabled", "true");
  // A mouse user can still click it; the click must not start a visit.
  await details.click({ force: true });
  releaseSave();
  await expect(page.getByText("Draft saved.")).toBeVisible();
  await expect(page).toHaveURL(/tab=drafts/);
  await expect(page.getByRole("button", { name: /Synthetic second draft/ })).toHaveCount(1);
  await page.unroute(/\/newsletters\/campaigns(\?|$)/);

  // The workspace dashboard links each newsletter draft to the same record.
  await page.goto("/");
  await page.getByRole("link", { name: /Synthetic detail draft/ }).click();
  await expect(page).toHaveURL(detailUrl);

  for (const variant of [socialVariants[1], socialVariants[2]]) {
    const english = await showVariant(page, variant, new URL(detailUrl).pathname);
    await expect(page.getByRole("heading", { level: 1, name: "Synthetic detail draft" })).toBeVisible();
    await expect(page.getByText(english ? "Draft" : "Borrador", { exact: true })).toBeVisible();
    await captureVariant(page, `newsletters-issue-detail-${variant.name}`);
  }
});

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

test("Newsletters write an issue as blocks, keep it across a reload, edit it in place and preview it", async ({
  page,
}) => {
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 1280, height: 900 });
  const workspace = await newsletterWorkspace(page, {
    name: "Newsletter Blocks User",
    email: "newsletter-blocks@example.test",
  });
  await page.goto(`/w/${workspace}/newsletters?tab=drafts`);
  const blocks = page.getByTestId("newsletter-block");

  // A plain-text draft stays text: it saves and reopens with the text editor.
  await page.getByLabel("Subject", { exact: true }).fill("Synthetic text letter");
  await page.getByLabel("Content", { exact: true }).fill("Plain synthetic text.");
  await page.getByRole("button", { name: "Save draft", exact: true }).click();
  await expect(page.getByRole("button", { name: /Synthetic text letter/ })).toHaveCount(1);
  await page.getByRole("button", { name: /Synthetic text letter/ }).click();
  await expect(page.getByLabel("Content", { exact: true })).toHaveValue("Plain synthetic text.");
  await expect(blocks).toHaveCount(0);
  await page.getByRole("button", { name: "Cancel", exact: true }).click();

  // Text with more paragraphs than a document holds stays text, and nothing is cut.
  const tooMany = Array.from({ length: 201 }, (_, index) => `Paragraph ${index + 1}`).join("\n\n");
  await page.getByLabel("Content", { exact: true }).fill(tooMany);
  await page.getByRole("button", { name: "Use blocks", exact: true }).click();
  await expect(page.getByRole("alert").filter({ hasText: "holds up to 200 blocks" })).toBeVisible();
  await expect(page.getByLabel("Content", { exact: true })).toHaveValue(tooMany);
  await expect(blocks).toHaveCount(0);

  // Blocks only when the author asks; each paragraph becomes a block.
  await page.getByLabel("Subject", { exact: true }).fill("Synthetic block letter");
  await page.getByLabel("Content", { exact: true }).fill("First synthetic paragraph.\n\nSecond synthetic paragraph.");
  await captureVariant(page, "newsletters-composer-text-desktop-light-en");
  await page.getByRole("button", { name: "Use blocks", exact: true }).click();
  await expect(blocks).toHaveCount(2);
  await expect(page.getByLabel("Content", { exact: true })).toHaveCount(0);
  await expect(blocks.nth(0).getByLabel("Text", { exact: true })).toHaveValue("First synthetic paragraph.");
  await expect(page.getByRole("alert").filter({ hasText: "holds up to 200 blocks" })).toHaveCount(0);

  // Removing the block after a divider puts focus on the divider, which has no field of its own.
  await page.getByLabel("New block", { exact: true }).selectOption("divider");
  await page.getByRole("button", { name: "Add block", exact: true }).click();
  await expect(blocks.nth(2)).toBeFocused();
  await page.getByLabel("New block", { exact: true }).selectOption("paragraph");
  await page.getByRole("button", { name: "Add block", exact: true }).click();
  await page.getByRole("button", { name: "Remove block 4", exact: true }).click();
  await expect(blocks).toHaveCount(3);
  await expect(blocks.nth(2)).toBeFocused();
  await page.getByRole("button", { name: "Remove block 3", exact: true }).click();
  await expect(blocks).toHaveCount(2);
  await expect(blocks.nth(1)).toBeFocused();

  // Add a heading, which takes focus, and move it to the top with the keyboard-reachable buttons.
  await page.getByLabel("New block", { exact: true }).selectOption("heading");
  await page.getByRole("button", { name: "Add block", exact: true }).click();
  await expect(blocks).toHaveCount(3);
  await expect(blocks.nth(2).getByLabel("Heading text", { exact: true })).toBeFocused();
  await page.keyboard.type("Synthetic heading");
  await page.getByRole("button", { name: "Move block 3 up", exact: true }).click();
  await page.getByRole("button", { name: "Move block 2 up", exact: true }).click();
  await expect(blocks.nth(0).getByLabel("Heading text", { exact: true })).toHaveValue("Synthetic heading");

  // An image without a safe address or a description is pointed out before anything is sent.
  await page.getByLabel("New block", { exact: true }).selectOption("image");
  await page.getByRole("button", { name: "Add block", exact: true }).click();
  await blocks.nth(3).getByLabel("Image address (https)", { exact: true }).fill("http://images.example.test/cover.png");
  let posted = 0;
  page.on("request", (request) => {
    if (request.method() === "POST" && /\/newsletters\/campaigns/.test(request.url())) posted += 1;
  });
  await page.getByRole("button", { name: "Save draft", exact: true }).click();
  await expect(blocks.nth(3).getByText("Use an image address that starts with https://.")).toBeVisible();
  await expect(blocks.nth(3).getByText(/Describe the image in one line/)).toBeVisible();
  await expect(blocks.nth(3).getByLabel("Image address (https)", { exact: true })).toBeFocused();
  expect(posted).toBe(0);
  await blocks.nth(3).getByLabel("Image address (https)", { exact: true }).fill("https://images.example.test/cover.png");
  await blocks.nth(3).getByLabel("Image description (alt text)", { exact: true }).fill("A synthetic cover");
  const composerAudit = await new AxeBuilder({ page }).include("form").analyze();
  expect(composerAudit.violations).toEqual([]);
  await captureVariant(page, "newsletters-composer-blocks-desktop-light-en");
  await page.getByRole("button", { name: "Save draft", exact: true }).click();
  // The earlier save's notice may still show, so wait for the saved row itself.
  await expect(page.getByRole("button", { name: /Synthetic block letter/ })).toHaveCount(1);
  expect(posted).toBe(1);

  // After a reload the saved blocks come back from the server, in order.
  await page.reload();
  await page.getByRole("button", { name: /Synthetic block letter/ }).click();
  await expect(blocks).toHaveCount(4);
  await expect(blocks.nth(0).getByLabel("Heading text", { exact: true })).toHaveValue("Synthetic heading");
  await expect(blocks.nth(2).getByLabel("Text", { exact: true })).toHaveValue("Second synthetic paragraph.");
  await expect(blocks.nth(3).getByLabel("Image description (alt text)", { exact: true })).toHaveValue(
    "A synthetic cover",
  );
  await expect(page.getByRole("button", { name: "Review and send", exact: true })).toBeEnabled();

  // Editing saves the same draft at its next revision.
  await blocks.nth(2).getByLabel("Text", { exact: true }).fill("Edited synthetic paragraph with <b>markup</b>.");
  await expect(page.getByText("Save your changes before sending.")).toBeVisible();
  await expect(page.getByRole("button", { name: "Review and send", exact: true })).toBeDisabled();
  await page.getByRole("button", { name: "Save draft", exact: true }).click();
  // Saving resets the composer, so the edit has landed once the composer is empty again.
  await expect(page.getByLabel("Subject", { exact: true })).toHaveValue("");
  await expect(page.getByRole("button", { name: /Synthetic block letter/ })).toHaveCount(1);

  // The server judges the rendered size and says so; the draft and its revision stay as they were.
  await page.getByRole("button", { name: /Synthetic block letter/ }).click();
  await blocks.nth(2).getByLabel("Text", { exact: true }).fill("y".repeat(100_001));
  await page.getByRole("button", { name: "Save draft", exact: true }).click();
  await expect(page.getByRole("alert").filter({ hasText: "over 100,000 bytes" })).toBeVisible();
  await page.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(page.getByRole("alert").filter({ hasText: "over 100,000 bytes" })).toHaveCount(0);

  // The detail page shows the server's email preview and the plain text that is sent.
  await page.getByRole("link", { name: "Details: Synthetic block letter", exact: true }).click();
  await expect(page.getByRole("heading", { level: 1, name: "Synthetic block letter" })).toBeVisible();
  await expect(page.getByText(/Revision 2$/)).toBeVisible();
  const preview = page.frameLocator('iframe[title="Email preview: Synthetic block letter"]');
  await expect(preview.getByRole("heading", { level: 2, name: "Synthetic heading" })).toBeVisible();
  await expect(preview.getByText("Edited synthetic paragraph with <b>markup</b>.")).toBeVisible();
  await expect(preview.locator("b")).toHaveCount(0);
  await expect(preview.getByRole("img", { name: "A synthetic cover" })).toHaveCount(1);
  await expect(page.getByTestId("newsletter-email-size")).toContainText(/Email size: [\d.]+ KB of 100 KB/);
  await expect(page.getByText(/Synthetic heading\n\nFirst synthetic paragraph\./)).toBeVisible();
  const detailAudit = await new AxeBuilder({ page }).analyze();
  expect(detailAudit.violations).toEqual([]);
  await captureVariant(page, "newsletters-issue-blocks-desktop-light-en");
  const detailPath = new URL(page.url()).pathname;

  // The publication has no language yet, so the email declares an undetermined one. An owner
  // chooses Spanish in Appearance; it is kept across a reload and the email declares it.
  await expect(preview.locator("html")).toHaveAttribute("lang", "und");
  await page.goto(`/w/${workspace}/newsletters?tab=appearance`);
  const language = page.getByLabel("Language of the issues", { exact: true });
  await expect(language).toHaveValue("");
  // A new publication has no description; setting the language must not need one.
  await expect(page.getByLabel("Description", { exact: true })).toHaveValue("");
  await language.selectOption("es");
  await page.getByRole("button", { name: "Save appearance", exact: true }).click();
  await expect(page.getByText("Appearance saved.", { exact: true })).toBeVisible();
  await page.reload();
  await expect(page.getByLabel("Language of the issues", { exact: true })).toHaveValue("es");
  await expect(page.getByLabel("Description", { exact: true })).toHaveValue("");
  const appearanceAudit = await new AxeBuilder({ page }).analyze();
  expect(appearanceAudit.violations).toEqual([]);
  await captureVariant(page, "newsletters-appearance-language-desktop-light-en");
  await page.goto(detailPath);
  await expect(preview.locator("html")).toHaveAttribute("lang", "es");

  for (const variant of socialVariants.slice(1)) {
    const english = await showVariant(page, variant, detailPath);
    await expect(page.getByRole("heading", { level: 1, name: "Synthetic block letter" })).toBeVisible();
    await expect(page.getByText(english ? "Email preview" : "Vista previa del correo", { exact: true })).toBeVisible();
    await captureVariant(page, `newsletters-issue-blocks-${variant.name}`);
  }
  for (const variant of socialVariants.slice(1)) {
    const english = await showVariant(page, variant, `/w/${workspace}/newsletters?tab=appearance`);
    await expect(
      page.getByLabel(english ? "Language of the issues" : "Idioma de las ediciones", { exact: true }),
    ).toHaveValue("es");
    await captureVariant(page, `newsletters-appearance-language-${variant.name}`);
  }
  for (const variant of [socialVariants[1], socialVariants[2]]) {
    const english = await showVariant(page, variant, `/w/${workspace}/newsletters?tab=drafts`);
    await page.getByRole("button", { name: /Synthetic block letter/ }).click();
    await expect(page.getByText(english ? "Content blocks" : "Bloques de contenido", { exact: true })).toBeVisible();
    await captureVariant(page, `newsletters-composer-blocks-${variant.name}`);
  }
});

test("Newsletters unsubscribe a reader with one mail-client POST and never from opening the link", async ({
  page,
  playwright,
}) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  const workspace = await newsletterWorkspace(page, {
    name: "Newsletter One-Click User",
    email: "newsletter-one-click@example.test",
  });
  await page.goto(`/w/${workspace}/newsletters?tab=subscribers`);
  for (const email of ["one-click-reader@example.test", "button-reader@example.test"]) {
    await page.getByLabel("Email", { exact: true }).fill(email);
    await page.getByLabel("Consent evidence", { exact: true }).fill("Synthetic one-click consent");
    await page.getByLabel("I have permission to send this person newsletters.").check();
    await page.getByRole("button", { name: "Add subscriber", exact: true }).click();
    await expect(page.getByText(email, { exact: true })).toBeVisible();
  }
  const subscriber = (email) =>
    sql(`SELECT id FROM newsletter_subscribers WHERE workspace_id = '${workspace}' AND email = '${email}'`);
  const status = (email) =>
    sql(`SELECT status FROM newsletter_subscribers WHERE workspace_id = '${workspace}' AND email = '${email}'`);
  const expiresAt = Math.floor(Date.now() / 1000) + 3600;
  const link = (email) =>
    `/newsletters/unsubscribe/${unsubscribeToken({ workspace, subscriber: subscriber(email), expires_at: expiresAt })}`;
  const oneClickLink = link("one-click-reader@example.test");

  // A reader, or a link scanner, opening the link only sees the confirmation page.
  const visitor = await page.context().browser().newContext();
  const reader = await visitor.newPage();
  for (const variant of [socialVariants[0], socialVariants[2]]) {
    await reader.context().addCookies([{ name: "pt_theme", value: variant.theme, url: base.origin }]);
    await reader.setViewportSize({ width: variant.width, height: variant.height });
    const opened = await reader.goto(oneClickLink);
    expect(opened.status()).toBe(200);
    await expect(reader.getByRole("heading", { level: 1, name: "Unsubscribe from this newsletter" })).toBeVisible();
    await expect(reader.getByRole("button", { name: "Unsubscribe", exact: true })).toBeVisible();
    const audit = await new AxeBuilder({ page: reader }).analyze();
    expect(audit.violations).toEqual([]);
    await captureVariant(reader, `newsletters-unsubscribe-confirmation-${variant.name}`);
  }
  expect(status("one-click-reader@example.test")).toBe("subscribed");

  // A mail client posts RFC 8058's body with no cookie and no CSRF token.
  const mailClient = await playwright.request.newContext({ baseURL: base.origin });
  const oneClick = () =>
    mailClient.post(oneClickLink, {
      form: { "List-Unsubscribe": "One-Click" },
      headers: { Origin: "https://mail.example.test" },
      maxRedirects: 0,
    });
  const first = await oneClick();
  expect(first.status()).toBe(200);
  expect(first.headers()["cache-control"]).toBe("no-store");
  expect(status("one-click-reader@example.test")).toBe("unsubscribed");
  // RFC 8058 prefers multipart/form-data; a repeat changes nothing and is never redirected.
  const repeat = await mailClient.post(oneClickLink, {
    multipart: { "List-Unsubscribe": "One-Click" },
    maxRedirects: 0,
  });
  expect(repeat.status()).toBe(200);
  const forged = await mailClient.post("/newsletters/unsubscribe/forged-link", {
    form: { "List-Unsubscribe": "One-Click" },
    maxRedirects: 0,
  });
  expect(forged.status()).toBe(404);
  // A later explicit double opt-in uses the same subscriber and a new consent generation.
  await reader.goto(`/newsletters/subscribe/${workspace}`);
  await reader.getByLabel("Email", { exact: true }).fill("one-click-reader@example.test");
  await reader.getByLabel("I agree to receive this newsletter.").check();
  await reader.getByRole("button", { name: "Subscribe", exact: true }).click();
  await expect(reader.getByText("If this address can subscribe, a confirmation email will be sent.")).toBeVisible();
  expect(status("one-click-reader@example.test")).toBe("pending");
  expect((await oneClick()).status()).toBe(200);
  expect(status("one-click-reader@example.test")).toBe("pending");
  // The actual signup generated and stored a confirmation, but the smoke mailer blocks
  // sending it. Read only the current synthetic row, not any real mailbox or credentials.
  const readerId = subscriber("one-click-reader@example.test");
  expect(/^[0-9a-f-]{36}$/.test(readerId)).toBe(true);
  const readConfirmation = () => sql(`SELECT json_build_object('token',m.token_encrypted,'digest',m.confirmation_digest,'state',m.send_state)
    FROM newsletter_confirmation_messages m JOIN newsletter_subscribers s ON s.id=m.subscriber_id
    WHERE s.workspace_id='${workspace}' AND s.id='${readerId}' AND s.email='one-click-reader@example.test'
      AND s.status='pending' AND m.confirmation_digest=s.confirmation_digest`);
  await expect.poll(() => JSON.parse(readConfirmation()).state, { timeout: 15_000 }).toBe("failed");
  const message = JSON.parse(readConfirmation());
  expect(message.state).toBe("failed");
  await reader.goto(`/newsletters/confirm/${smokeConfirmationToken(message.token, message.digest)}`);
  await reader.getByRole("button", { name: "Confirm", exact: true }).click();
  await expect(reader.getByText("Your subscription is confirmed.")).toBeVisible();
  expect(status("one-click-reader@example.test")).toBe("subscribed");
  expect((await oneClick()).status()).toBe(200);
  expect(status("one-click-reader@example.test")).toBe("subscribed");
  await reader.goto(oneClickLink); // An intentional new human choice through the original URL.
  expect(status("one-click-reader@example.test")).toBe("subscribed");
  await reader.getByRole("button", { name: "Unsubscribe", exact: true }).click();
  await expect(reader.getByText("You have been unsubscribed.", { exact: true })).toBeVisible();
  expect(status("one-click-reader@example.test")).toBe("unsubscribed");
  await mailClient.dispose();
  expect(status("button-reader@example.test")).toBe("subscribed");

  // The confirmation page's button still works for a reader whose mail app has no button.
  await reader.context().addCookies([{ name: "pt_theme", value: "light", url: base.origin }]);
  await reader.setViewportSize({ width: 1280, height: 900 });
  await reader.goto(link("button-reader@example.test"));
  await reader.getByRole("button", { name: "Unsubscribe", exact: true }).click();
  await expect(reader.getByText("You have been unsubscribed.", { exact: true })).toBeVisible();
  await captureVariant(reader, "newsletters-unsubscribe-done-desktop-light-en");
  expect(status("button-reader@example.test")).toBe("unsubscribed");
  await visitor.close();

  await page.goto(`/w/${workspace}/newsletters?tab=subscribers`);
  await expect(page.getByText("one-click-reader@example.test", { exact: true })).toBeVisible();
  const events = sql(`SELECT COUNT(*) FROM outbox_events WHERE stream_id = 'workspace:${workspace}'
    AND payload->>'action' = 'subscriber_unsubscribed'`);
  expect(events).toBe("3");
});

test("Newsletters screens render their own content on desktop and mobile in both themes and languages", async ({
  page,
}) => {
  test.setTimeout(180_000);
  await enroll(page, { name: "Newsletter Screens User", email: "newsletter-screens@example.test" });
  const newslettersHref = await page
    .getByRole("navigation", { name: "Products" })
    .getByRole("link", { name: "Newsletters", exact: true })
    .getAttribute("href");
  const workspace = /\/w\/([0-9a-f-]{36})\/newsletters/.exec(newslettersHref ?? "")?.[1];
  expect(workspace).toBeDefined();

  await page.goto(`/w/${workspace}/newsletters?tab=drafts`);
  await page.getByLabel("Subject", { exact: true }).fill("Synthetic welcome issue");
  await page.getByLabel("Content", { exact: true }).fill("Synthetic fixture content for screenshots.");
  await page.getByRole("button", { name: "Save draft", exact: true }).click();
  await expect(page.getByRole("button", { name: /Synthetic welcome issue/ })).toBeVisible();
  await page.goto(`/w/${workspace}/newsletters?tab=subscribers`);
  await page.getByLabel("Email", { exact: true }).fill("reader@example.test");
  await page.getByLabel("Consent evidence", { exact: true }).fill("Synthetic fixture consent");
  await page.getByLabel("I have permission to send this person newsletters.").check();
  await page.getByRole("button", { name: "Add subscriber", exact: true }).click();
  await expect(page.getByText("reader@example.test", { exact: true })).toBeVisible();

  const screens = [
    { tab: "overview", heading: ["Overview", "Resumen"] },
    { tab: "drafts", heading: ["Drafts", "Borradores"] },
    { tab: "subscribers", heading: ["Subscribers", "Suscriptores"] },
    { tab: "sending", heading: ["Sending", "Envío"] },
    { tab: "workflows", heading: ["Workflows", "Flujos de trabajo"] },
  ];
  const variants = [
    { name: "desktop-light-en", width: 1280, height: 900, theme: "light", language: "en" },
    { name: "mobile-dark-es", width: 390, height: 844, theme: "dark", language: "es" },
  ];
  for (const variant of variants) {
    const english = await showVariant(page, variant, `/w/${workspace}/newsletters`);
    await expect(page.locator("html")).toHaveAttribute("data-theme-mode", variant.theme);
    for (const screen of screens) {
      await page.goto(`/w/${workspace}/newsletters?tab=${screen.tab}`);
      await expect(
        page.getByRole("heading", { level: 1, name: screen.heading[english ? 0 : 1], exact: true }),
      ).toBeVisible();
      await captureVariant(page, `newsletters-${screen.tab}-${variant.name}`);
    }
  }

  await showVariant(page, variants[0], `/w/${workspace}/newsletters`);
  await expect(page.getByRole("heading", { name: "Set up this publication", exact: true })).toBeVisible();
  // The overview reads only recorded data: one subscriber, no deliveries, so no delivery percentage.
  await expect(page.getByText("100% of 1 recorded", { exact: true })).toBeVisible();
  await expect(page.getByText("No deliveries recorded yet.", { exact: true })).toBeVisible();
  const setup = page.getByRole("listitem").filter({ hasText: "Add your first subscribers" });
  await expect(setup.getByText("Done", { exact: true })).toBeVisible();
  await page
    .getByRole("listitem")
    .filter({ hasText: "Save a template" })
    .getByRole("link", { name: "Open: Save a template" })
    .click();
  await expect(page).toHaveURL(/tab=templates/);
  await expect(page.getByRole("heading", { level: 1, name: "Templates", exact: true })).toBeVisible();

  await page.goto(`/w/${workspace}/newsletters`);
  const overviewA11y = await new AxeBuilder({ page }).analyze();
  expect(overviewA11y.violations).toEqual([]);
});

test("product rail and contextual navigation switch products without changing workspace data", async ({
  page,
}) => {
  test.setTimeout(180_000);
  await page.setViewportSize({ width: 1280, height: 900 });
  await enroll(page, { name: "Sidebar User", email: "sidebar@example.test" });
  await page.goto("/");
  const productRail = page.getByRole("navigation", { name: "Products" });
  const workspaceRail = page.getByRole("navigation", { name: "Workspace settings and workspaces" });
  await expect(productRail.locator("xpath=..")).toHaveCSS("width", "64px");
  await expect(page.locator('[data-slot="sidebar"]')).toHaveCSS("width", "224px");
  await expect(productRail.getByRole("link", { name: "Social", exact: true })).toBeVisible();
  await expect(productRail.getByRole("link", { name: "Newsletters", exact: true })).toBeVisible();
  await expect(workspaceRail.getByRole("link", { name: "Settings", exact: true })).toHaveAttribute(
    "href",
    /\/workspaces\/[0-9a-f-]{36}$/,
  );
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
  await page.getByRole("menuitem", { name: "Personal workspace" }).click();
  await page.waitForLoadState("networkidle");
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
