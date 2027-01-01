import AxeBuilder from "@axe-core/playwright";
import { execFileSync } from "node:child_process";
import { expect, test } from "@playwright/test";
import { enroll, makeWorkspace, signOut, sql } from "../fixtures/pt-hub.mjs";
import { localDateTime, pickSchedule, schedulePicker } from "../fixtures/social.mjs";

const base = new URL(process.env.PT_HUB_SMOKE_URL);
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
    const scheduledSlot = `${scheduled.value.slice(0, 10)}-${Number(scheduled.value.slice(11, 13))}`;
    await expect(
      weekCalendar
        .getByRole("gridcell")
        .filter({ has: member.locator(`[data-calendar-slot="${scheduledSlot}"]`) })
        .getByRole("button", { name: /Publicación editada para LinkedIn/ }),
    ).toBeVisible();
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
