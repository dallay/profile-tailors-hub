import {createServer} from "node:http";
import {expect, test} from "@playwright/test";
import {enroll} from "./fixtures/pt-hub.mjs";

const base = new URL(process.env.PT_HUB_SMOKE_URL);

/** A small news site on loopback: a page that links its RSS feed, and the feed. */
async function newsSite() {
    const date = (minutes) => new Date(Date.now() - minutes * 60_000).toUTCString();
    const item = (guid, title, minutes) =>
        `<item><title>${title}</title><link>https://news.example.com/${guid}</link><guid>${guid}</guid>` +
        `<pubDate>${date(minutes)}</pubDate><description>Notes about ${title}</description></item>`;
    let reads = 0;
    const server = createServer((request, response) => {
        if (request.url === "/") {
            response.writeHead(200, {"content-type": "text/html"});
            response.end('<html><head><link rel="alternate" type="application/rss+xml" href="/rss"></head></html>');
        } else if (request.url === "/rss") {
            reads += 1;
            const items = [item("a", "Rust in production", 90), item("b", "Kanban for writers", 30)];
            if (reads > 1) items.unshift(item("c", "Fresh launch notes", 5));
            response.writeHead(200, {"content-type": "application/rss+xml"});
            response.end(`<?xml version="1.0"?><rss version="2.0"><channel><title>Loopback News</title>` +
                `<link>https://news.example.com/</link>${items.join("")}</channel></rss>`);
        } else {
            response.writeHead(404);
            response.end();
        }
    });
    await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
    return {server, url: `http://127.0.0.1:${server.address().port}`};
}

test("Idea feeds: follow a site, read and filter its articles, refresh, save one as an idea and stop following", async ({page}) => {
    test.setTimeout(120_000);
    const site = await newsSite();
    try {
        await page.context().addCookies([
            {name: "pt_theme", value: "light", url: base.origin},
            {name: "pt_language", value: "en", url: base.origin},
        ]);
        await page.setViewportSize({width: 1440, height: 900});
        await enroll(page, {name: "Idea feeds", email: "idea-feeds@example.test"});

        await page.getByRole("navigation", {name: "Products"}).getByRole("link", {name: "Ideas", exact: true}).click();
        await page.getByRole("link", {name: "Feeds", exact: true}).click();
        await expect(page).toHaveURL(/\/ideas\/feeds$/);
        await expect(page.getByText("No feeds yet", {exact: true})).toBeVisible();

        // An address that is not on the public internet is refused, and the dialog says why.
        await page.getByRole("button", {name: "Add a feed", exact: true}).click();
        const dialog = page.getByRole("dialog", {name: "New feed"});
        const address = dialog.getByLabel("Feed or website address", {exact: true});
        await expect(address).toBeFocused();
        await address.fill("http://10.0.0.1/rss");
        await dialog.getByRole("button", {name: "Add feed", exact: true}).click();
        await expect(dialog.getByText(/public internet/)).toBeVisible();

        // The site's page is enough: its RSS link is found.
        await address.fill(`${site.url}/`);
        await address.press("Enter");
        await expect(dialog).toBeHidden();
        const filter = page.getByRole("navigation", {name: "Filter by feed", exact: true});
        await expect(filter.getByRole("link", {name: "Loopback News", exact: true})).toBeVisible();
        const articles = page.getByRole("article");
        await expect(articles).toHaveCount(2);
        await expect(articles.first()).toContainText("Kanban for writers");
        await expect(articles.first()).toContainText("30 minutes ago");
        await expect(articles.first().getByRole("link", {name: /Kanban for writers/})).toHaveAttribute(
            "href",
            "https://news.example.com/b",
        );

        await filter.getByRole("link", {name: "Loopback News", exact: true}).click();
        await expect(page).toHaveURL(/feed=[0-9a-f-]{36}/);
        await expect(filter.getByRole("link", {name: "Loopback News", exact: true})).toHaveAttribute("aria-current", "page");
        await filter.getByRole("link", {name: "All feeds", exact: true}).click();
        await expect(page).toHaveURL(/\/ideas\/feeds$/);

        // The button refreshes what was not read in the last minute: right after adding, nothing.
        await page.getByRole("button", {name: "Refresh", exact: true}).click();
        await expect(articles).toHaveCount(2);

        // Saving opens the idea editor filled from the article, to file and tag it first.
        await page.getByRole("button", {name: "Save Kanban for writers as an idea", exact: true}).click();
        const editor = page.getByRole("dialog", {name: "New idea"});
        await expect(editor.getByLabel("Title", {exact: true})).toHaveValue("Kanban for writers");
        await expect(editor.getByLabel("Title", {exact: true})).toBeFocused();
        await expect(editor.getByLabel("Notes", {exact: true})).toHaveValue(
            "Notes about Kanban for writers\n\nhttps://news.example.com/b",
        );
        await expect(editor.getByRole("link", {name: "From news.example.com", exact: true})).toHaveAttribute(
            "href",
            "https://news.example.com/b",
        );
        await expect(editor.getByRole("button", {name: "Add image", exact: true})).toBeVisible();
        await editor.getByLabel("Group", {exact: true}).selectOption({label: "To do"});
        await editor.getByRole("button", {name: "Tags", exact: true}).click();
        await page.getByLabel("New tag", {exact: true}).fill("Reading");
        await page.getByRole("button", {name: "Add tag", exact: true}).click();
        await expect(page.getByRole("checkbox", {name: "Reading", exact: true})).toBeChecked();
        await page.keyboard.press("Escape");
        await expect(editor.getByRole("list", {name: "Tags"})).toContainText("Reading");
        await editor.getByRole("button", {name: "Save idea", exact: true}).click();
        await expect(editor).toBeHidden();
        await expect(articles.first().getByRole("button", {name: "Saved", exact: true})).toBeDisabled();

        await page.getByRole("navigation", {name: "Product navigation"}).getByRole("link", {name: "Ideas", exact: true}).click();
        const todo = page.getByRole("region", {name: "To do", exact: true});
        await expect(todo.getByRole("button", {name: "Kanban for writers", exact: true})).toBeVisible();
        await expect(todo.getByRole("article")).toContainText("Reading");
        await todo.getByRole("button", {name: "Kanban for writers", exact: true}).click();
        const saved = page.getByRole("dialog", {name: "Edit idea"});
        await expect(saved.getByRole("link", {name: "From news.example.com", exact: true})).toBeVisible();
        await saved.getByRole("button", {name: "Cancel", exact: true}).click();

        await page.getByRole("link", {name: "Feeds", exact: true}).click();
        await page.getByRole("button", {name: "Actions for Loopback News", exact: true}).click();
        await page.getByRole("menuitem", {name: "Stop following", exact: true}).click();
        const confirm = page.getByRole("alertdialog");
        await expect(confirm).toContainText("Stop following Loopback News?");
        await confirm.getByRole("button", {name: "Stop following", exact: true}).click();
        await expect(page.getByText("No feeds yet", {exact: true})).toBeVisible();
    } finally {
        site.server.close();
    }
});
