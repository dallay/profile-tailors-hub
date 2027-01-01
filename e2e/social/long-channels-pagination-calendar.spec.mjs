import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { enroll, sql } from "../fixtures/pt-hub.mjs";
import { captureVariant, showMonthOf, showVariant, socialVariants, startSocial } from "../fixtures/social.mjs";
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
      let markInFlight;
      const inFlight = new Promise((resolve) => {
        markInFlight = resolve;
      });
      let releaseThird;
      const thirdGate = new Promise((resolve) => {
        releaseThird = resolve;
      });
      let thirdRequests = 0;
      await owner.route(toThird, async (route) => {
        thirdRequests += 1;
        markInFlight();
        await thirdGate;
        await route.continue();
      });
      await next(owner).click();
      await inFlight;
      await next(owner).click({ force: true });
      releaseThird();
      await expect(rows(owner)).toHaveCount(6);
      await expect(rows(owner).last()).toContainText("Long draft- 001");
      await expect(next(owner)).toBeDisabled();
      expect(thirdRequests).toBe(1);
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
      const monthWindowLoaded = owner.waitForResponse((response) => {
        if (response.request().method() !== "GET") return false;
        const url = new URL(response.url());
        return url.pathname.endsWith("/publishing") && url.searchParams.get("view") === "month" && url.searchParams.has("from");
      });
      await owner.getByRole("button", { name: "Month", exact: true }).click();
      await monthWindowLoaded;
      await expect(owner).toHaveURL(/view=month/);
      await showMonthOf(owner, day, true);
      await expect(owner.getByRole("button", { name: /Long dense-/ })).toHaveCount(3);
      // Open the week once the month window response has settled and the overflow trigger is visible.
      const denseMoreButton = owner.getByRole("button", { name: /^\+57 more posts on/ });
      await expect(denseMoreButton).toBeVisible();
      await denseMoreButton.click();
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
