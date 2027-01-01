import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { enroll, makeWorkspace, sql } from "../fixtures/pt-hub.mjs";
import { captureVariant, showVariant, socialPost } from "../fixtures/social.mjs";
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
