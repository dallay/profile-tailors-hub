import AxeBuilder from "@axe-core/playwright";
import {expect, test} from "@playwright/test";
import {enroll, sql} from "./fixtures/pt-hub.mjs";

const base = new URL(process.env.PT_HUB_SMOKE_URL);

// Every delivery state and outcome the summary counts, as rows the product records after sending.
// Synthetic addresses only; nothing is sent.
const rows = [
    ["sent-a", "subscribed", "sent", "delivered"],
    ["sent-b", "subscribed", "sent", "bounced_temporary"],
    ["pending", "subscribed", "pending", null],
    ["sending", "subscribed", "sending", null],
    ["uncertain", "subscribed", "uncertain", null],
    ["failed", "unsubscribed", "failed", "bounced"],
    ["suppressed", "unsubscribed", "suppressed", "complained"],
    ["waiting", "pending", null, null],
];

const literal = (value) => (value === null ? "NULL" : `'${value}'`);

function seed(publication) {
    const subscribers = rows
        .map(
            ([name, status]) =>
                `(p.workspace_id,p.id,'analytics-${name}@example.test','Synthetic smoke fixture',0,'${status}')`,
        )
        .join(",");
    sql(`INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status)
       SELECT v.* FROM newsletter_publications p,
       LATERAL (VALUES ${subscribers}) v WHERE p.id='${publication}'`);
    const campaign = sql(`INSERT INTO newsletter_campaigns(workspace_id,publication_id,subject,body,created_at,updated_at)
       SELECT workspace_id,id,'Synthetic analytics issue','Synthetic',0,0 FROM newsletter_publications
       WHERE id='${publication}' RETURNING id`);
    for (const [name, , state, outcome] of rows.filter(([, , state]) => state)) {
        sql(`INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,publication_id,state,provider_outcome)
         SELECT '${campaign}',id,publication_id,'${state}',${literal(outcome)} FROM newsletter_subscribers
         WHERE publication_id='${publication}' AND email='analytics-${name}@example.test'`);
    }
}

async function counter(page, title, value) {
    const card = page.locator('[data-slot="card"]').filter({has: page.getByText(title, {exact: true})});
    await expect(card).toHaveCount(1);
    await expect(card.locator("p").first()).toHaveText(String(value));
}

test("Newsletters analytics and deliverability show the recorded counts in every theme and language", async ({
                                                                                                                 page,
                                                                                                             }) => {
    test.setTimeout(180_000);
    await enroll(page, {name: "Newsletter Analytics User", email: "newsletter-analytics@example.test"});
    const href = await page
        .getByRole("navigation", {name: "Products"})
        .getByRole("link", {name: "Newsletters", exact: true})
        .getAttribute("href");
    const workspace = /\/w\/([0-9a-f-]{36})\/newsletters/.exec(href ?? "")?.[1];
    expect(workspace).toBeDefined();
    await page.goto(`/w/${workspace}/newsletters`);
    const publication = sql(
        `SELECT id FROM newsletter_publications WHERE workspace_id='${workspace}' ORDER BY id LIMIT 1`,
    );
    expect(publication).toMatch(/^[0-9a-f-]{36}$/);
    seed(publication);

    const variants = [
        {name: "desktop-light-en", width: 1280, height: 900, theme: "light", language: "en"},
        {name: "desktop-dark-es", width: 1280, height: 900, theme: "dark", language: "es"},
        {name: "mobile-dark-en", width: 390, height: 844, theme: "dark", language: "en"},
        {name: "mobile-light-es", width: 390, height: 844, theme: "light", language: "es"},
    ];
    for (const variant of variants) {
        await page.context().addCookies(
            ["language", "theme"].map((key) => ({name: `pt_${key}`, value: variant[key], url: base.origin})),
        );
        await page.setViewportSize({width: variant.width, height: variant.height});
        const en = variant.language === "en";

        await page.goto(`/w/${workspace}/newsletters?tab=analytics`);
        await expect(page.locator("html")).toHaveAttribute("data-theme-mode", variant.theme);
        await expect(page.getByRole("heading", {
            level: 1,
            name: en ? "Analytics" : "Analítica",
            exact: true
        })).toBeVisible();
        await counter(page, en ? "Subscribers" : "Suscriptores", 8);
        await counter(page, en ? "Active subscribers" : "Suscriptores activos", 5);
        await counter(page, en ? "Sent deliveries" : "Entregas enviadas", 2);
        await counter(page, en ? "Pending" : "Pendientes", 2);
        await counter(page, en ? "Uncertain" : "Inciertas", 1);
        await counter(page, en ? "Failed" : "Fallidas", 1);
        if (process.env.SAAS_SCREENSHOT_DIR)
            await page.screenshot({
                path: `${process.env.SAAS_SCREENSHOT_DIR}/newsletters-analytics-${variant.name}.png`,
                fullPage: true,
                animations: "disabled",
            });

        await page.goto(`/w/${workspace}/newsletters?tab=deliverability`);
        await expect(
            page.getByRole("heading", {level: 1, name: en ? "Deliverability" : "Entregabilidad", exact: true}),
        ).toBeVisible();
        await counter(page, en ? "Bounced" : "Rebotados", 2);
        await counter(page, en ? "Complaints" : "Quejas", 1);
        await counter(page, en ? "Suppressed" : "Suprimidos", 1);
        if (process.env.SAAS_SCREENSHOT_DIR)
            await page.screenshot({
                path: `${process.env.SAAS_SCREENSHOT_DIR}/newsletters-deliverability-${variant.name}.png`,
                fullPage: true,
                animations: "disabled",
            });
    }

    for (const tab of ["analytics", "deliverability"]) {
        await page.goto(`/w/${workspace}/newsletters?tab=${tab}`);
        const scan = await new AxeBuilder({page}).analyze();
        expect(scan.violations).toEqual([]);
    }
});
