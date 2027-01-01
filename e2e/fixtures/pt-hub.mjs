import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { expect } from "@playwright/test";

const base = new URL(process.env.PT_HUB_SMOKE_URL);
export const password = "smoke-test-only-password";
let lastRegistrationAt = 0;

async function waitForRegistrationCapacity(page) {
  const remaining = 16_000 - (Date.now() - lastRegistrationAt);
  if (lastRegistrationAt && remaining > 0) await page.waitForTimeout(remaining);
  lastRegistrationAt = Date.now();
}

function logFiles() {
  return [process.env.SAAS_SMOKE_LOG, process.env.SAAS_QUEUE_LOG].filter(Boolean);
}

export function logOffsets() {
  return logFiles().map((path) => readFileSync(path).length);
}

export function logSince(offsets) {
  return logFiles()
    .map((path, index) => readFileSync(path).subarray(offsets[index]).toString())
    .join("\n")
    .replaceAll("&amp;", "&");
}

export async function setupSmokePage(
  page,
  { theme = "light", language = "en", viewport = { width: 1280, height: 900 } } = {},
) {
  await page.context().addCookies([
    { name: "pt_theme", value: theme, url: base.origin },
    { name: "pt_language", value: language, url: base.origin },
  ]);
  await page.setViewportSize(viewport);
}

export async function enroll(page, { name, email, invite, showTour = false }) {
  const logStart = logOffsets();
  await page.goto(invite ?? "/register");
  await page.getByLabel("Name", { exact: true }).fill(name);
  await page.getByLabel("Email", { exact: true }).fill(email);
  await page.getByLabel("Password", { exact: true }).fill(password);
  await page.getByLabel("Confirm password", { exact: true }).fill(password);
  await waitForRegistrationCapacity(page);
  await page.getByRole("button", { name: "Create an account", exact: true }).click();
  await expect(page).toHaveURL(/\/verify-email$/);
  const blocked = await page.request.get("/workspaces", { maxRedirects: 0 });
  expect(blocked.status()).toBe(302);
  expect(blocked.headers().location).toContain("/verify-email");

  let verification;
  await expect
    .poll(
      () => {
        const log = logSince(logStart);
        const candidates =
          log.match(
            /http:\/\/127\.0\.0\.1:\d+\/verify-email\/[0-9a-f-]{36}\/[a-f0-9]+\?expires=\d+&signature=[a-f0-9]+/g,
          ) ?? [];
        verification = candidates.find((candidate) => new URL(candidate).origin === base.origin);
        return Boolean(verification);
      },
      { message: "Verification link appears in the local test mailer" },
    )
    .toBe(true);
  const verified = await page.goto(verification);
  expect(verified?.ok()).toBe(true);
  if (new URL(page.url()).pathname !== "/") await page.goto("/");
  if (showTour) return;

  // The workspace tour is opt-in and does not block first-run navigation.
  await expect(page.getByRole("dialog", { name: "Your workspace" })).toHaveCount(0);
  await page.goto("/workspaces");
  await expect(page.getByRole("row").filter({ hasText: "Personal workspace" })).toBeVisible();
}

export async function makeWorkspace(page, name) {
  await page.goto("/workspaces");
  await page.getByRole("button", { name: "New workspace" }).click();
  await page.getByLabel("New workspace name").fill(name);
  await page.getByRole("button", { name: "Create workspace" }).click();
  await expect(page.getByRole("heading", { name, exact: true })).toBeVisible();
  return new URL(page.url()).pathname;
}

/**
 * Runs one SQL statement against the smoke database, for state the product can no longer create.
 * It runs psql inside the smoke database container, so the host needs no PostgreSQL client.
 */
export function sql(statement) {
  const database = new URL(process.env.DATABASE_URL);
  return execFileSync(
    process.env.PT_HUB_SMOKE_DOCKER,
    [
      "exec",
      "--env",
      `PGPASSWORD=${decodeURIComponent(database.password)}`,
      process.env.PT_HUB_SMOKE_DB_CONTAINER,
      "psql",
      "--no-password",
      "-h",
      "127.0.0.1",
      "-U",
      decodeURIComponent(database.username),
      "-d",
      database.pathname.slice(1),
      "-v",
      "ON_ERROR_STOP=1",
      "-Atqc",
      statement,
    ],
    { encoding: "utf8" },
  ).trim();
}
