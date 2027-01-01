import { defineConfig } from "@playwright/test";

const url = new URL(process.env.PT_HUB_SMOKE_URL ?? "about:blank");
if (
  url.protocol !== "http:" ||
  url.hostname !== "127.0.0.1" ||
  !url.port ||
  !process.env.SAAS_SMOKE_LOG ||
  !process.env.SAAS_QUEUE_LOG ||
  !process.env.PT_HUB_SMOKE_BIN
) {
  throw new Error("Use pnpm test:e2e to start an isolated smoke-test environment.");
}

const isWireMock = process.env.SAAS_SMOKE_SOCIAL === "wiremock";

export default defineConfig({
  testDir: "./e2e",
  testMatch: isWireMock ? "**/social-wiremock.spec.mjs" : "**/*.spec.mjs",
  ...(isWireMock ? {} : { testIgnore: "**/social-wiremock.spec.mjs" }),
  fullyParallel: false,
  workers: 1,
  forbidOnly: Boolean(process.env.CI),
  outputDir: ".playwright-smoke",
  use: {
    baseURL: url.origin,
    browserName: "chromium",
    screenshot: "only-on-failure",
    // No traces: verification URLs are credentials, including in disposable environments.
  },
});
