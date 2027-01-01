import { expect, test } from "@playwright/test";
import { enroll, setupSmokePage } from "./fixtures/pt-hub.mjs";

test("Feedback: renders Margindrop heading, account notice, and unconfigured fallback without errors", async ({
  page,
}) => {
  test.setTimeout(90_000);
  await setupSmokePage(page);
  // Step 1: Avoid external Gravatar ?d=404 avatar lookups so console errors strictly reflect Hub behavior.
  const transparentPng = Buffer.from(
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=",
    "base64",
  );
  await page.route("https://gravatar.com/**", (route) =>
    route.fulfill({ status: 200, contentType: "image/png", body: transparentPng }),
  );
  await enroll(page, { name: "Feedback member", email: "feedback-member@example.test" });

  // Step 2: Attach listeners right before navigating to Feedback.vue so we isolate errors from this route.
  const consoleErrors = [];
  const pageErrors = [];
  page.on("console", (msg) => {
    if (msg.type() === "error") consoleErrors.push(msg.text());
  });
  page.on("pageerror", (error) => {
    pageErrors.push(error.message);
  });

  // Step 3: Navigate to the workspace Feedback integration page via the product rail.
  await page.getByRole("navigation", { name: "Products" }).getByRole("link", { name: "Feedback", exact: true }).click();
  await expect(page).toHaveURL(/\/w\/[0-9a-f-]{36}\/feedback$/);

  // Step 4: Verify Feedback.vue renders heading, description, account notice, and unconfigured Margindrop fallback.
  await expect(page.getByRole("heading", { name: "Margindrop", exact: true })).toBeVisible();
  await expect(
    page.getByText("Collect and review feedback in your existing Margindrop workspace.", { exact: true }),
  ).toBeVisible();
  await expect(
    page.getByText(
      "Margindrop manages its own accounts and workspaces. You may need to sign in separately and choose the correct workspace.",
      { exact: true },
    ),
  ).toBeVisible();
  await expect(page.getByText("The Margindrop connection has not been configured.", { exact: true })).toBeVisible();
  await expect(page.getByRole("link", { name: "Open Margindrop", exact: true })).toHaveCount(0);

  expect(consoleErrors).toEqual([]);
  expect(pageErrors).toEqual([]);
});
