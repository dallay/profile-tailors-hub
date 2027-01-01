import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { enroll, makeWorkspace, sql } from "../fixtures/pt-hub.mjs";
import { captureVariant, showVariant } from "../fixtures/social.mjs";

const base = new URL(process.env.PT_HUB_SMOKE_URL);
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
