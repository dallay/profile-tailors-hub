import { createCipheriv, createDecipheriv, createHash, createHmac, randomBytes } from "node:crypto";
import { expect } from "@playwright/test";
import { enroll } from "./pt-hub.mjs";

export async function newsletterWorkspace(page, user) {
  await enroll(page, user);
  const href = await page
    .getByRole("navigation", { name: "Products" })
    .getByRole("link", { name: "Newsletters", exact: true })
    .getAttribute("href");
  const workspace = /\/w\/([0-9a-f-]{36})\/newsletters/.exec(href ?? "")?.[1];
  expect(workspace).toBeDefined();
  return workspace;
}

// Seals an unsubscribe link the way the server does (AES-256-CBC with an HMAC, under this run's
// throwaway APP_KEY), so the browser can open a real link without any send leaving the machine.
export function unsubscribeToken(grant) {
  const key = Buffer.from(process.env.APP_KEY.replace(/^base64:/, ""), "base64");
  const iv = randomBytes(16);
  const cipher = createCipheriv("aes-256-cbc", key, iv);
  const value = Buffer.concat([cipher.update(JSON.stringify(grant)), cipher.final()]).toString("base64");
  const ivText = iv.toString("base64");
  const mac = createHmac("sha256", key).update(ivText).update(value).digest("hex");
  const payload = Buffer.from(JSON.stringify({ iv: ivText, value, mac, tag: "" })).toString("base64");
  return Buffer.from(payload).toString("base64url");
}

// The smoke process deliberately refuses newsletter sends in local mode. Only read an exact
// synthetic confirmation from its disposable database, using the run's throwaway APP_KEY.
export function smokeConfirmationToken(encrypted, digest) {
  const key = Buffer.from(process.env.APP_KEY.replace(/^base64:/, ""), "base64");
  const { iv, value, mac } = JSON.parse(Buffer.from(encrypted, "base64").toString("utf8"));
  expect(createHmac("sha256", key).update(iv).update(value).digest("hex") === mac).toBe(true);
  const decipher = createDecipheriv("aes-256-cbc", key, Buffer.from(iv, "base64"));
  const token = JSON.parse(Buffer.concat([decipher.update(Buffer.from(value, "base64")), decipher.final()]).toString("utf8"));
  expect(/^[0-9a-f]{64}$/.test(token)).toBe(true);
  expect(createHash("sha256").update(token).digest("hex") === digest).toBe(true);
  return token;
}
