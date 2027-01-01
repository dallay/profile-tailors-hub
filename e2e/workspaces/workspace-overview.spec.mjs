import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { verifyWorkspaceTour } from "../fixtures/guided-tour.mjs";
import { enroll } from "../fixtures/pt-hub.mjs";

const base = new URL(process.env.PT_HUB_SMOKE_URL);
test("workspace overview shows empty states, real drafts, quick actions, and the tour", async ({
  page,
}) => {
  test.setTimeout(180_000);
  // Step 1: Enroll a new user and verify empty-state overview widgets, quick actions, and a11y.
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
  // Step 2: Create a real Social draft via the workspace API.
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

  // Step 3: Reload the overview to confirm the draft appears under Continue working, then run the workspace tour.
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
