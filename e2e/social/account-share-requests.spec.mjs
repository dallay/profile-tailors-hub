import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { enroll, makeWorkspace, sql } from "../fixtures/pt-hub.mjs";
import { captureVariant, showVariant } from "../fixtures/social.mjs";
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
