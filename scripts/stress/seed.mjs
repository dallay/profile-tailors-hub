import {writeFileSync} from "node:fs";
import {chromium} from "@playwright/test";
import {enroll, makeWorkspace} from "../../e2e/fixtures/pt-hub.mjs";

const base = new URL(process.env.PT_HUB_SMOKE_URL);

const browser = await chromium.launch();
try {
    const context = await browser.newContext({baseURL: base.origin});
    const page = await context.newPage();
    await enroll(page, {name: "Stress Owner", email: "stress-owner@example.test"});
    await makeWorkspace(page, "Stress fixture");
    const cookies = Object.fromEntries(
        (await context.cookies(base.origin)).map(({name, value}) => [name, value]),
    );
    writeFileSync(process.env.STRESS_COOKIES, JSON.stringify(cookies), {mode: 0o600});
} finally {
    await browser.close();
}
