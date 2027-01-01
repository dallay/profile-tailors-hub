import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { newsletterWorkspace } from "../fixtures/newsletters.mjs";
import { captureVariant, showVariant, socialVariants } from "../fixtures/social.mjs";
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
