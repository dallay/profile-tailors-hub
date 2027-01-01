import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { newsletterWorkspace, smokeConfirmationToken, unsubscribeToken } from "../fixtures/newsletters.mjs";
import { sql } from "../fixtures/pt-hub.mjs";
import { captureVariant, socialVariants } from "../fixtures/social.mjs";

const base = new URL(process.env.PT_HUB_SMOKE_URL);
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
