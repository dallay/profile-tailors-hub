import {expect, test} from "@playwright/test";
import {enroll} from "./fixtures/pt-hub.mjs";

const base = new URL(process.env.PT_HUB_SMOKE_URL);

test("Idea templates: write with an icon, search, edit, and start an idea from one", async ({page}) => {
    test.setTimeout(120_000);
    await page.context().addCookies([
        {name: "pt_theme", value: "light", url: base.origin},
        {name: "pt_language", value: "en", url: base.origin},
    ]);
    await page.setViewportSize({width: 1280, height: 900});
    await enroll(page, {name: "Idea templates", email: "idea-templates@example.test"});

    await page.getByRole("navigation", {name: "Products"}).getByRole("link", {name: "Ideas", exact: true}).click();
    const productNavigation = page.getByRole("navigation", {name: "Product navigation"});
    await productNavigation.getByRole("link", {name: "Templates", exact: true}).click();
    await expect(page).toHaveURL(/\/w\/[0-9a-f-]{36}\/ideas\/templates$/);
    await expect(productNavigation.getByRole("link", {name: "Templates", exact: true})).toHaveAttribute("aria-current", "page");
    await expect(page.getByText("No templates yet", {exact: true})).toBeVisible();

    for (const [name, text] of [
        ["Weekly recap", "Three wins and one lesson from [week]"],
        ["Launch thread", "1/ We shipped [feature] today"],
    ]) {
        await page.getByRole("button", {name: "New template", exact: true}).first().click();
        const editor = page.getByRole("dialog", {name: "New template"});
        await editor.getByLabel("Name", {exact: true}).fill(name);
        await editor.getByLabel("Text", {exact: true}).fill(text);
        await expect(editor.getByLabel("Who can see it", {exact: true})).toHaveValue("workspace");
        await editor.getByRole("button", {name: "Save template", exact: true}).click();
        await expect(editor).toBeHidden();
        await expect(page.getByRole("button", {name, exact: true})).toBeVisible();
    }

    // An icon and a description show on the card.
    await page.getByRole("button", {name: "New template", exact: true}).first().click();
    const iconEditor = page.getByRole("dialog", {name: "New template"});
    await expect(iconEditor.getByLabel("Name", {exact: true})).toBeFocused();
    await iconEditor.getByLabel("Name", {exact: true}).fill("Customer story");
    await iconEditor.getByRole("button", {name: "Choose an icon", exact: true}).click();
    await page.getByRole("button", {name: "🙌", exact: true}).click();
    await expect(iconEditor.getByRole("button", {name: "Change icon 🙌", exact: true})).toBeVisible();
    await iconEditor.getByLabel("Description", {exact: true}).fill("After a customer call");
    await iconEditor.getByLabel("Who can see it", {exact: true}).selectOption("private");
    await iconEditor.getByRole("button", {name: "Save template", exact: true}).click();
    await expect(iconEditor).toBeHidden();
    const story = page.locator("article").filter({hasText: "Customer story"});
    await expect(story).toContainText("🙌");
    await expect(story).toContainText("After a customer call");
    await expect(story).toContainText("Only you");

    // Search narrows the list by name, description or text.
    const search = page.getByRole("searchbox", {name: "Search templates"});
    await search.fill("customer call");
    await expect(page.getByRole("button", {name: "Customer story", exact: true})).toBeVisible();
    await expect(page.getByRole("button", {name: "Launch thread", exact: true})).toHaveCount(0);
    await search.fill("shipped");
    await expect(page.getByRole("button", {name: "Launch thread", exact: true})).toBeVisible();
    await expect(page.getByRole("button", {name: "Weekly recap", exact: true})).toHaveCount(0);
    await search.fill("nothing like this");
    await expect(page.getByText("No template matches “nothing like this”.")).toBeVisible();
    await search.fill("");

    // Edit one; the change survives a reload.
    await page.getByRole("button", {name: "Weekly recap", exact: true}).click();
    const edit = page.getByRole("dialog", {name: "Edit template"});
    await edit.getByLabel("Name", {exact: true}).fill("Friday recap");
    await edit.getByRole("button", {name: "Save", exact: true}).click();
    await expect(edit).toBeHidden();
    await page.reload();
    await expect(page.getByRole("button", {name: "Friday recap", exact: true})).toBeVisible();

    // Someone else saves first: the draft stays, and saving it again is still refused.
    await page.getByRole("button", {name: "Friday recap", exact: true}).click();
    const mine = page.getByRole("dialog", {name: "Edit template"});
    await mine.getByLabel("Text", {exact: true}).fill("My draft");
    const other = await page.context().newPage();
    await other.goto(page.url());
    await other.getByRole("button", {name: "Friday recap", exact: true}).click();
    const theirs = other.getByRole("dialog", {name: "Edit template"});
    await theirs.getByLabel("Text", {exact: true}).fill("Their change");
    await theirs.getByRole("button", {name: "Save", exact: true}).click();
    await expect(theirs).toBeHidden();
    await other.close();
    const conflict = mine.getByText("Someone changed this template while you were editing.", {exact: false});
    for (let attempt = 0; attempt < 2; attempt += 1) {
        await mine.getByRole("button", {name: "Save", exact: true}).click();
        await expect(conflict).toBeVisible();
        await expect(mine.getByLabel("Text", {exact: true})).toHaveValue("My draft");
        await expect(mine.getByLabel("Name", {exact: true})).toHaveValue("Friday recap");
    }
    await mine.getByRole("button", {name: "Cancel", exact: true}).click();
    await expect(page.locator("article").filter({hasText: "Friday recap"})).toContainText("Their change");

    // Use one as an idea: the board opens with it.
    await page.getByRole("button", {name: "Use Launch thread as an idea", exact: true}).click();
    await expect(page).toHaveURL(/\/w\/[0-9a-f-]{36}\/ideas$/);
    const unassigned = page.getByRole("region", {name: "Unassigned", exact: true});
    await expect(unassigned.getByRole("button", {name: "Launch thread", exact: true})).toBeVisible();
});
