import {expect, test} from "@playwright/test";
import {enroll, sql} from "./fixtures/pt-hub.mjs";

const base = new URL(process.env.PT_HUB_SMOKE_URL);
const oldest = "asset-001.png";

async function screenshot(page, name) {
    if (process.env.SAAS_SCREENSHOT_DIR) {
        // Await only images actually visible in the viewport/compact scroller; offscreen thumbnails
        // deliberately remain lazy. This keeps evidence free of transient loading placeholders.
        await page.waitForFunction(() => Array.from(document.querySelectorAll('img[loading="lazy"][src*="/media/"]')).every((image) => {
            if (image.closest('[aria-hidden="true"]')) return true;
            const rect = image.getBoundingClientRect();
            const scroller = image.closest('.overflow-y-auto')?.getBoundingClientRect();
            const visible = rect.width > 0 && rect.height > 0 && rect.top < innerHeight && rect.bottom > 0
                && (!scroller || (rect.top < scroller.bottom && rect.bottom > scroller.top));
            return !visible || (image.complete && image.naturalWidth > 0);
        }));
        await page.screenshot({path: `${process.env.SAAS_SCREENSHOT_DIR}/${name}.png`, animations: "disabled"});
    }
}

async function retryFailedPageNavigation(page, endpoint, direction, failRequest) {
    let failOnce = true;
    const handler = async (route) => {
        if (failOnce && route.request().method() === "GET") {
            failOnce = false;
            return failRequest(route);
        }
        await route.continue();
    };
    await page.route(endpoint, handler);
    try {
        await page.getByRole("button", {name: direction, exact: true}).click();
        await expect(page.getByRole("alert")).toContainText("Could not load images");
        await page.getByRole("button", {name: "Retry", exact: true}).click();
        await expect(page.getByText("Page 2", {exact: true})).toBeVisible();
        await expect(page.getByRole("button", {name: /^(asset-\d{3}|newest)\.png$/})).toHaveCount(50);
    } finally {
        await page.unroute(endpoint, handler);
    }
}

test("Media library pages and restores a selected older image", async ({page}) => {
    test.setTimeout(120_000);
    await enroll(page, {name: "Media pagination", email: "media-pagination@example.test"});
    const social = await page.getByRole("navigation", {name: "Products"}).getByRole("link", {
        name: "Social",
        exact: true
    }).getAttribute("href");
    const workspace = /\/w\/([0-9a-f-]{36})\/publishing/.exec(social ?? "")?.[1];
    expect(workspace).toBeDefined();
    const path = `/w/${workspace}/publishing?view=media&network=linkedin`;
    await page.context().addCookies([{name: "pt_theme", value: "light", url: base.origin}, {
        name: "pt_language",
        value: "en",
        url: base.origin
    }]);
    await page.setViewportSize({width: 1280, height: 900});
    await page.goto(path);
    await page.locator('input[type="file"]').setInputFiles({
        name: "newest.png",
        mimeType: "image/png",
        buffer: await page.screenshot()
    });
    await expect(page.getByRole("button", {name: "newest.png", exact: true})).toBeVisible();
    // Synthetic rows share one actual image in the disposable PostgreSQL tenant; all UUIDs have
    // the same time component. This exercises the stable tie-break and more than two pages.
    sql(`INSERT INTO media_files(id,workspace_id,user_id,digest,name,created_by,updated_by,visibility)
    SELECT ('01900000-0000-7000-8000-' || lpad(g::text,12,'0'))::uuid,
      workspace_id,user_id,digest,'asset-' || lpad(g::text,3,'0') || '.png',created_by,updated_by,'workspace'
    FROM media_files CROSS JOIN generate_series(1,105) g
    WHERE workspace_id='${workspace}' AND name='newest.png'`);
    await page.reload();
    await expect(page.getByRole("button", {name: "asset-105.png", exact: true})).toBeVisible();
    await screenshot(page, "media-library-first-page");
    await expect(page.getByRole("button", {name: /^(asset-\d{3}|newest)\.png$/})).toHaveCount(50);
    const endpoint = new RegExp(`/w/${workspace}/media(?:\\?|$)`);
    await retryFailedPageNavigation(page, endpoint, "Next page", (route) =>
        route.fulfill({status: 500, body: "synthetic failure"}));
    await page.getByRole("button", {name: "Next page", exact: true}).click();
    await expect(page.getByRole("button", {name: /^(asset-\d{3}|newest)\.png$/})).toHaveCount(6);
    await expect(page.getByRole("button", {name: oldest, exact: true})).toBeVisible();
    await expect(page.getByRole("button", {name: "Next page", exact: true})).toBeDisabled();
    await retryFailedPageNavigation(page, endpoint, "Previous page", (route) => route.abort("failed"));

    // A post, even an idea, goes to a connected channel.
    await page.getByRole("button", {name: "Connect simulator", exact: true}).click();
    await expect(page.getByRole("button", {name: "Disconnect", exact: true})).toBeVisible();
    await page.getByRole("button", {name: "New post", exact: true}).click();
    const editor = page.getByRole("dialog");
    await editor.getByLabel("Post text", {exact: true}).fill("Older image draft");
    await editor.getByRole("button", {name: "Add image", exact: true}).click();
    const picker = page.getByRole("dialog", {name: "Add images", exact: true});
    const loadMore = picker.getByRole("button", {name: "Load more", exact: true});
    await loadMore.click();
    await loadMore.click();
    const oldestTile = picker.getByRole("button", {name: oldest, exact: true});
    await oldestTile.click();
    await expect(oldestTile).toHaveAttribute("aria-pressed", "true");
    await expect.poll(() => oldestTile.locator("img").evaluate((image) => image.naturalWidth)).toBeGreaterThan(0);
    const oldestSrc = await oldestTile.locator("img").getAttribute("src");
    await screenshot(page, "media-picker-old-selection");
    await picker.getByRole("button", {name: "Add image", exact: true}).click();
    await expect(picker).toHaveCount(0);
    const postImages = editor.getByRole("list", {name: "Post images"}).locator("img");
    await expect(postImages).toHaveAttribute("src", oldestSrc);
    await editor.getByRole("button", {name: "Save idea", exact: true}).click();
    await expect(page).toHaveURL(/view=ideas/);
    await page.getByRole("button", {name: /Older image draft/}).first().click();
    await expect(postImages).toHaveCount(1);
    await expect(postImages).toHaveAttribute("src", oldestSrc);
    await editor.getByRole("button", {name: "Add more", exact: true}).click();
    await expect(picker).toBeVisible();
    await picker.locator('input[type="file"]').setInputFiles({
        name: "new-selection.png",
        mimeType: "image/png",
        buffer: await page.screenshot()
    });
    await expect(picker.getByRole("button", {
        name: "new-selection.png",
        exact: true
    })).toHaveAttribute("aria-pressed", "true");
    await screenshot(page, "media-picker-upload-selection");
    await page.context().addCookies([{name: "pt_theme", value: "dark", url: base.origin}, {
        name: "pt_language",
        value: "es",
        url: base.origin
    }]);
    await page.setViewportSize({width: 390, height: 844});
    await page.goto(path);
    await expect(page.getByRole("heading", {name: "Biblioteca de imágenes", exact: true})).toBeVisible();
    await expect(page.getByRole("button", {name: "Página siguiente", exact: true})).toBeEnabled();
    await expect(page.getByRole("button", {name: /^(asset-\d{3}|newest|new-selection)\.png$/})).toHaveCount(50);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth)).toBe(true);
    await screenshot(page, "media-library-mobile-dark-es");
    // The next real request observes archival, and does not leave the prior tenant metadata visible.
    sql(`UPDATE workspaces SET archived_at=EXTRACT(EPOCH FROM NOW())::bigint WHERE id='${workspace}'`);
    await page.getByRole("button", {name: "Página siguiente", exact: true}).click();
    await expect(page.getByRole("button", {name: /^(asset-\d{3}|newest|new-selection)\.png$/})).toHaveCount(0);
    await expect(page.getByRole("alert")).toContainText("No se pudieron cargar las imágenes. Inténtalo de nuevo.");
    const retry = page.getByRole("button", {name: "Reintentar", exact: true});
    await expect(retry).toBeVisible();
    const retried = page.waitForRequest((request) => endpoint.test(request.url()) && request.method() === "GET");
    await retry.click();
    expect(new URL((await retried).url()).searchParams.has("after")).toBe(false);
    await expect(page.getByRole("alert")).toContainText("No se pudieron cargar las imágenes");
});

test("Media library refreshes after a closed picker upload", async ({page}) => {
    await enroll(page, {name: "Media upload lifetime", email: "media-upload-lifetime@example.test"});
    const social = await page.getByRole("navigation", {name: "Products"}).getByRole("link", {
        name: "Social",
        exact: true
    }).getAttribute("href");
    const workspace = /\/w\/([0-9a-f-]{36})\/publishing/.exec(social ?? "")?.[1];
    expect(workspace).toBeDefined();
    await page.goto(`/w/${workspace}/publishing?view=media&network=linkedin`);
    await expect(page.getByText("No images yet", {exact: true})).toBeVisible();
    await page.getByRole("button", {name: "New post", exact: true}).click();
    await page.getByRole("dialog").getByRole("button", {name: "Add image", exact: true}).click();
    const picker = page.getByRole("dialog", {name: "Add images", exact: true});
    const endpoint = new RegExp(`/w/${workspace}/media(?:\\?|$)`);
    let finish;
    const responseGate = new Promise((resolve) => {
        finish = resolve;
    });
    let uploaded = false;
    await page.route(endpoint, async (route) => {
        if (route.request().method() !== "POST") return route.continue();
        const response = await route.fetch();
        uploaded = response.ok();
        await responseGate;
        await route.fulfill({response});
    });
    try {
        await picker.locator('input[type="file"]').setInputFiles({
            name: "late-upload.png",
            mimeType: "image/png",
            buffer: await page.screenshot()
        });
        await expect.poll(() => uploaded).toBe(true);
        // Close the picker, then the composer, while the upload response is still held back.
        await page.keyboard.press("Escape");
        await expect(picker).toHaveCount(0);
        await page.keyboard.press("Escape");
        await expect(page.getByRole("dialog")).toHaveCount(0);
        finish();
        await expect(page.getByRole("button", {name: "late-upload.png", exact: true})).toBeVisible();
    } finally {
        finish();
        await page.unroute(endpoint);
    }
});
