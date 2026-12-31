import {expect, test} from "@playwright/test";
import {enroll} from "./fixtures/pt-hub.mjs";

const base = new URL(process.env.PT_HUB_SMOKE_URL);

const column = (page, name) => page.getByRole("region", {name, exact: true});

test("Ideas board: write with tags, emoji and images, move by menu, drag and editor, and keep the order", async ({page}) => {
    test.setTimeout(120_000);
    await page.context().addCookies([
        {name: "pt_theme", value: "light", url: base.origin},
        {name: "pt_language", value: "en", url: base.origin},
    ]);
    await page.setViewportSize({width: 1440, height: 900});
    await enroll(page, {name: "Ideas board", email: "ideas-board@example.test"});

    await page.getByRole("navigation", {name: "Products"}).getByRole("link", {name: "Ideas", exact: true}).click();
    await expect(page).toHaveURL(/\/w\/[0-9a-f-]{36}\/ideas$/);
    const workspace = /\/w\/([0-9a-f-]{36})\/ideas/.exec(page.url())[1];
    for (const name of ["Unassigned", "To do", "In progress", "Done"]) {
        await expect(column(page, name)).toBeVisible();
    }

    // Write an idea in To do with a new tag, an emoji and an image.
    await page.getByRole("button", {name: "New idea in To do", exact: true}).click();
    const editor = page.getByRole("dialog", {name: "New idea"});
    await expect(editor.getByLabel("Group", {exact: true})).toHaveValue(/[0-9a-f-]{36}/);
    await expect(editor.getByLabel("Title", {exact: true})).toBeFocused();
    await editor.getByLabel("Title", {exact: true}).fill("Launch thread");
    await editor.getByLabel("Notes", {exact: true}).fill("Five lessons from the launch ");
    await editor.getByRole("button", {name: "Emoji", exact: true}).click();
    await page.getByRole("button", {name: "🚀", exact: true}).click();
    await expect(editor.getByLabel("Notes", {exact: true})).toHaveValue("Five lessons from the launch 🚀");
    await editor.getByRole("button", {name: "Tags", exact: true}).click();
    await page.getByLabel("New tag", {exact: true}).fill("Launch");
    await page.getByRole("button", {name: "Add tag", exact: true}).click();
    await expect(page.getByRole("checkbox", {name: "Launch", exact: true})).toBeChecked();
    await page.keyboard.press("Escape");
    await expect(editor.getByRole("list", {name: "Tags"})).toContainText("Launch");
    // The same image picker as the post composer: upload from the computer, then add.
    await editor.getByRole("button", {name: "Add image", exact: true}).click();
    const picker = page.getByRole("dialog", {name: "Add images", exact: true});
    await picker.getByLabel("Image files to upload", {exact: true}).setInputFiles({
        name: "launch.png",
        mimeType: "image/png",
        buffer: await page.screenshot(),
    });
    await picker.getByRole("button", {name: "Add image", exact: true}).click();
    await expect(picker).toHaveCount(0);
    await expect(editor.getByRole("list", {name: "Images", exact: true}).locator("img")).toBeVisible();
    await expect(editor.getByLabel("Only me", {exact: true})).toBeDisabled();
    await editor.getByRole("button", {name: "Save idea", exact: true}).click();
    await expect(editor).toBeHidden();
    await expect(column(page, "To do").getByRole("button", {name: "Launch thread", exact: true})).toBeVisible();
    await expect(column(page, "To do").getByRole("article").locator("img")).toBeVisible();

    await page.getByRole("button", {name: "New idea", exact: true}).first().click();
    const second = page.getByRole("dialog", {name: "New idea"});
    await second.getByLabel("Title", {exact: true}).fill("Customer story");
    await second.getByRole("button", {name: "Save idea", exact: true}).click();
    await expect(column(page, "Unassigned").getByRole("button", {name: "Customer story", exact: true})).toBeVisible();

    // The keyboard path: the card's Move menu.
    await column(page, "To do").getByRole("button", {name: "Move Launch thread", exact: true}).click();
    await page.getByRole("menuitem", {name: "In progress", exact: true}).click();
    await expect(column(page, "In progress").getByRole("button", {name: "Launch thread", exact: true})).toBeVisible();

    // Drag the other idea on top of it: it lands first in In progress. Cards turn draggable again
    // only once the previous move is saved.
    const story = () => page.getByRole("article").filter({hasText: "Customer story"});
    await expect(story()).toHaveAttribute("draggable", "true");
    await story().dragTo(column(page, "In progress").getByRole("article").filter({hasText: "Launch thread"}), {
        targetPosition: {x: 20, y: 4},
    });
    const inProgress = column(page, "In progress").getByRole("heading", {level: 3});
    await expect(inProgress).toHaveText(["Customer story", "Launch thread"]);
    await expect(story()).toHaveAttribute("draggable", "true");

    // Keyboard ordering within the column: Move down.
    await column(page, "In progress").getByRole("button", {name: "Move Customer story", exact: true}).click();
    await page.getByRole("menuitem", {name: "Move down", exact: true}).click();
    await expect(inProgress).toHaveText(["Launch thread", "Customer story"]);
    await expect(story()).toHaveAttribute("draggable", "true");

    await page.reload();
    await expect(inProgress).toHaveText(["Launch thread", "Customer story"]);

    // Edit keeps the tag and the image, and moves the idea from its header; the tag filter narrows
    // the board.
    await column(page, "In progress").getByRole("button", {name: "Launch thread", exact: true}).click();
    const edit = page.getByRole("dialog", {name: "Edit idea"});
    await expect(edit.getByLabel("Title", {exact: true})).toHaveValue("Launch thread");
    // Writing starts at the title, never on Delete.
    await expect(edit.getByLabel("Title", {exact: true})).toBeFocused();
    await expect(edit.getByRole("list", {name: "Tags"})).toContainText("Launch");
    await expect(edit.getByRole("list", {name: "Images", exact: true}).locator("img")).toBeVisible();
    await edit.getByLabel("Title", {exact: true}).fill("Launch thread, part 1");
    await edit.getByLabel("Group", {exact: true}).selectOption({label: "Done"});
    await edit.getByRole("button", {name: "Save", exact: true}).click();
    await expect(edit).toBeHidden();
    const done = column(page, "Done").getByRole("heading", {level: 3});
    await expect(done).toHaveText(["Launch thread, part 1"]);
    await expect(inProgress).toHaveText(["Customer story"]);
    await page.getByRole("button", {name: "Tags", exact: true}).click();
    await page.getByRole("checkbox").first().check();
    await page.keyboard.press("Escape");
    await expect(done).toHaveText(["Launch thread, part 1"]);
    await expect(inProgress).toHaveCount(0);
    await page.getByRole("button", {name: /^Tags/}).click();
    await page.getByRole("button", {name: "Show all ideas", exact: true}).click();
    await page.keyboard.press("Escape");

    // Gallery shows the same ideas.
    await page.getByRole("button", {name: "Gallery", exact: true}).click();
    await expect(page.getByRole("article")).toHaveCount(2);

    // Social no longer has its own ideas; an old link lands here.
    await page.goto(`/w/${workspace}/publishing?view=ideas`);
    await expect(page).toHaveURL(new RegExp(`/w/${workspace}/ideas$`));
});
