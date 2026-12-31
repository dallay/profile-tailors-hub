# Ideas content garden: board, idea editor and templates

## Application Overview

The Ideas product of the hub (`/w/{workspace}/ideas` and `/w/{workspace}/ideas/templates`), phase 2. Explored live on the local dev server: rail link "Ideas"; sidebar group with "Ideas" and "Templates"; board header "Tags" filter popover ("Show ideas with these tags") and a "Layout" group with "Board"/"Gallery"; columns as regions "Unassigned", "To do", "In progress", "Done" with a count, "New idea in <column>" and (except Unassigned) "Actions for <column>" with "Rename" and "Delete group"; a "New group" button opening a "New group" dialog (Name, Save disabled until filled); cards as articles with a title button and "Move <title>" menu ("Move up"/"Move down", then "Move to" each other column). The idea editor dialog ("New idea"/"Edit idea") has a header combobox "Group" and a "Tags" button (popover with tag checkboxes, "New tag" with placeholder "Tag name", "Colour of the new tag" select defaulting to Blue, "Add tag" disabled while empty), "Title", "Notes", an "Emoji" button (popover with groups Writing, Work, People, Learning, Nature), an "Images" group ("Drag images here or choose files. Up to 5 MB each.", "Choose files"), "Only me" (new ideas only), and "Cancel"/"Save idea" ("Save" and "Delete idea" when editing). Templates page: empty state "No templates yet" with "Create a template", page action "New template"; the "New template" dialog has "Choose an icon" + "Name" (placeholder "Weekly tip"), "Description", "Text", "Who can see it" (Only me / Everyone in the workspace, default workspace) and "Save template" disabled until named.

Starting state for every test: a freshly signed-up owner in their own workspace (use the `enroll` fixture in an isolated `pnpm test:e2e` environment), English UI, light theme, 1440x900, no ideas, tags or templates. Tests that need a teammate add a member to that workspace. Each test creates its own data.

Issues found while exploring, now fixed and guarded by tests 1.4, 1.5 and 1.6: the "New idea" editor opened with focus on the "Group" select instead of "Title"; the "Edit idea" editor opened with focus on "Delete idea", so Enter started a delete; the "New template" editor opened with focus on "Choose an icon" instead of "Name"; the "New group" dialog logged a Reka warning for a missing dialog description. The focus fix also keeps focus inside the dialog while it opens, so the browser logs no aria-hidden warning.

## Test Scenarios

### 1. 1. Navigation and dialogs

**Seed:** `e2e/seed.spec.ts`

#### 1.1. Ideas opens from the product rail with the four starting columns

**File:** `e2e/ideas/navigation.spec.mjs`

**Steps:**
  1. In the "Products" navigation click "Ideas"
    - expect: The URL ends with /w/{workspace}/ideas
    - expect: Regions "Unassigned", "To do", "In progress" and "Done" are visible, each showing 0 and "Drop ideas here"
    - expect: The sidebar lists "Ideas" (current) and "Templates"
    - expect: "Board" is pressed in the "Layout" group

#### 1.2. Old Social ideas link redirects to the board

**File:** `e2e/ideas/navigation.spec.mjs`

**Steps:**
  1. Visit /w/{workspace}/publishing?view=ideas
    - expect: The URL becomes /w/{workspace}/ideas

#### 1.3. Unassigned has no column actions

**File:** `e2e/ideas/navigation.spec.mjs`

**Steps:**
  1. Look at the header of the "Unassigned" region
    - expect: It has "New idea in Unassigned" but no "Actions for Unassigned" button
  2. Click "Actions for To do"
    - expect: A menu offers "Rename" and "Delete group"

#### 1.4. New idea editor focuses the title

**File:** `e2e/ideas/navigation.spec.mjs`

**Steps:**
  1. Click "New idea in In progress"
    - expect: The "New idea" dialog opens with "Group" set to "In progress"
    - expect: Keyboard focus is in "Title"

#### 1.5. Edit idea editor does not focus the delete button

**File:** `e2e/ideas/navigation.spec.mjs`

**Steps:**
  1. Create an idea "Focus check", then click its title on the board
    - expect: The "Edit idea" dialog opens
    - expect: Keyboard focus is in "Title", not on "Delete idea"
  2. Press Enter
    - expect: No "Delete this idea?" confirmation opens

#### 1.6. Dialogs open without accessibility warnings

**File:** `e2e/ideas/navigation.spec.mjs`

**Steps:**
  1. Open and cancel, in turn, "New idea", "New group" and "New template"
    - expect: The browser console has no warning about a missing dialog Description or about aria-hidden on a focused element
    - expect: "New template" opens with focus in "Name"

### 2. 2. Writing ideas

**Seed:** `e2e/seed.spec.ts`

#### 2.1. Create an idea in a column

**File:** `e2e/ideas/writing.spec.mjs`

**Steps:**
  1. Click "New idea in To do", fill "Title" with "Launch thread" and "Notes" with "Five lessons from the launch", click "Save idea"
    - expect: The dialog closes
    - expect: The "To do" region shows a card "Launch thread" with the notes excerpt and a count of 1

#### 2.2. Page action creates in Unassigned

**File:** `e2e/ideas/writing.spec.mjs`

**Steps:**
  1. Click the header "New idea", fill "Title" with "Customer story", click "Save idea"
    - expect: The editor's "Group" showed "Unassigned"
    - expect: The card appears in "Unassigned"

#### 2.3. An empty idea cannot be saved; notes alone are enough

**File:** `e2e/ideas/writing.spec.mjs`

**Steps:**
  1. Open "New idea" and leave both fields empty
    - expect: "Save idea" is disabled
  2. Type only spaces in "Title"
    - expect: "Save idea" stays disabled
  3. Type "Just a note" in "Notes" and save
    - expect: A card with no title showing "Just a note" appears

#### 2.4. Field limits

**File:** `e2e/ideas/writing.spec.mjs`

**Steps:**
  1. Open "New idea", paste 250 characters into "Title" and 25,000 into "Notes"
    - expect: "Title" keeps 200 characters and "Notes" 20,000
    - expect: Saving succeeds

#### 2.5. Enter in the title saves

**File:** `e2e/ideas/writing.spec.mjs`

**Steps:**
  1. Open "New idea", type "Quick one" in "Title" and press Enter
    - expect: The idea is saved and the dialog closes

#### 2.6. Cancel, Close and Escape discard a draft

**File:** `e2e/ideas/writing.spec.mjs`

**Steps:**
  1. Open "New idea", type a title, click "Cancel"
    - expect: No card was created
  2. Repeat with "Close" and with Escape, then reopen "New idea"
    - expect: No card was created and the reopened editor is empty

#### 2.7. Private idea is hidden from teammates

**File:** `e2e/ideas/writing.spec.mjs`

**Steps:**
  1. As the owner, create "Secret plan" with "Only me" checked
    - expect: The owner sees the card
  2. Sign in as a member of the same workspace and open the board
    - expect: The member does not see "Secret plan"
    - expect: Requesting /w/{workspace}/ideas/{id} as the member answers 404

#### 2.8. Visibility is set only at creation

**File:** `e2e/ideas/writing.spec.mjs`

**Steps:**
  1. Open an existing idea
    - expect: The "Edit idea" dialog has no "Only me" checkbox

### 3. 3. Tags

**Seed:** `e2e/seed.spec.ts`

#### 3.1. Create a tag from the editor; Escape closes only the popover

**File:** `e2e/ideas/tags.spec.mjs`

**Steps:**
  1. Open "New idea", type a title, click the dialog's "Tags" button
    - expect: The popover says "No tags yet. Create the first one below."
    - expect: "Add tag" is disabled
  2. Type "Launch" in "New tag", keep "Blue", click "Add tag"
    - expect: The checkbox "Launch" is checked
    - expect: The "Tags" button shows 1
  3. Press Escape once
    - expect: The popover closes and the "New idea" dialog stays open with the typed title
    - expect: A "Launch" badge shows under the title
  4. Click "Save idea"
    - expect: The card carries the "Launch" badge

#### 3.2. Toggle existing tags

**File:** `e2e/ideas/tags.spec.mjs`

**Steps:**
  1. Create tags "Launch" and "Growth"; in a new idea check "Growth", uncheck and recheck "Launch", save
    - expect: The badges under the title follow the checkboxes
    - expect: The card carries exactly "Launch" and "Growth"

#### 3.3. Duplicate tag name is refused

**File:** `e2e/ideas/tags.spec.mjs`

**Steps:**
  1. With a tag "Launch", add "launch" from the popover
    - expect: No second tag is created
    - expect: An error is shown and the editor stays open with its content

#### 3.4. Filter the board by tag

**File:** `e2e/ideas/tags.spec.mjs`

**Steps:**
  1. Create "Launch thread" tagged "Launch" and "Customer story" without tags
    - expect: Both cards are visible
  2. Click the board "Tags" button, check "Launch", press Escape
    - expect: Only "Launch thread" is visible
    - expect: Cards are not draggable while the filter is on
  3. Open "Tags" again and click "Show all ideas"
    - expect: Both cards are visible again

#### 3.5. Empty tag filter

**File:** `e2e/ideas/tags.spec.mjs`

**Steps:**
  1. With no tags, click the board "Tags" button
    - expect: The popover reads "Show ideas with these tags" and "No tags yet. Add them when you write an idea."

### 4. 4. Emoji and images in the editor

**Seed:** `e2e/seed.spec.ts`

#### 4.1. Insert an emoji at the cursor

**File:** `e2e/ideas/editor-media.spec.mjs`

**Steps:**
  1. Open "New idea", type "Five lessons from the launch " in "Notes", click "Emoji" then "🚀"
    - expect: "Notes" reads "Five lessons from the launch 🚀"
    - expect: The emoji popover closes and focus returns to "Notes" after the emoji
  2. Put the cursor after "Five" and insert "👋"; select "launch" and insert "🌍"
    - expect: The emoji goes in at the cursor and replaces the selection

#### 4.2. Upload images by choosing files and remove one

**File:** `e2e/ideas/editor-media.spec.mjs`

**Steps:**
  1. Open "New idea", type a title, click "Choose files" and pick two PNG files under 5 MB
    - expect: "Uploading…" shows while uploading
    - expect: Thumbnails "Image 1" and "Image 2" appear with "Remove image 1" and "Remove image 2"
    - expect: "Only me" is disabled with the hint "Remove the images to keep it to yourself…"
  2. Click "Remove image 1" and save, then reopen the idea
    - expect: The card shows the remaining image as its cover
    - expect: The editor lists one image

#### 4.3. Drag and drop images

**File:** `e2e/ideas/editor-media.spec.mjs`

**Steps:**
  1. Drag an image file onto "Drag images here or choose files"
    - expect: The area highlights while dragging
    - expect: The thumbnail appears after the drop

#### 4.4. Wrong type and oversize files are refused

**File:** `e2e/ideas/editor-media.spec.mjs`

**Steps:**
  1. Choose a .txt file
    - expect: Nothing is attached and an error says the file is not an image
  2. Choose an image larger than 5 MB
    - expect: Nothing is attached and an error says it is larger than 5 MB

#### 4.5. Private ideas take no images

**File:** `e2e/ideas/editor-media.spec.mjs`

**Steps:**
  1. Open "New idea" and check "Only me"
    - expect: The images area is replaced by "Private ideas cannot carry images, because uploaded images are shared with the workspace."

#### 4.6. Image limit and duplicates

**File:** `e2e/ideas/editor-media.spec.mjs`

**Steps:**
  1. Upload the same file twice
    - expect: It is attached once
  2. Attach 20 images
    - expect: The drop area disappears; no 21st image can be added

### 5. 5. Editing, moving and deleting

**Seed:** `e2e/seed.spec.ts`

#### 5.1. Edit keeps tags and images

**File:** `e2e/ideas/editing.spec.mjs`

**Steps:**
  1. Create an idea with a tag and an image, then open it from its card
    - expect: "Edit idea" shows the title, notes, tag badge and image thumbnail
  2. Change the title and click "Save"
    - expect: The card shows the new title, the tag and the cover

#### 5.2. Move from the editor header

**File:** `e2e/ideas/editing.spec.mjs`

**Steps:**
  1. Open an idea in "To do", choose "Done" in "Group", click "Save"
    - expect: The card moves to the end of "Done" and the counts update

#### 5.3. Conflicting edits from two tabs

**File:** `e2e/ideas/editing.spec.mjs`

**Steps:**
  1. Open the same idea in two tabs; save a title change in tab 1, then a notes change in tab 2
    - expect: Tab 2 shows an error that the idea changed and keeps its draft
    - expect: Tab 1's title is not overwritten

#### 5.4. Move with the keyboard menu and reorder

**File:** `e2e/ideas/editing.spec.mjs`

**Steps:**
  1. Create "A" then "B" in "In progress"; open "Move A"
    - expect: The menu shows "Move down" (no "Move up" for the first card) and "Move to" with the other columns
  2. Choose "Move down"
    - expect: The order is B, A
  3. Open "Move B" and choose "Done"
    - expect: B moves to "Done"

#### 5.5. Drag and drop keeps its order after a reload

**File:** `e2e/ideas/editing.spec.mjs`

**Steps:**
  1. Drag a card from "Unassigned" onto the top of the first card in "In progress"
    - expect: It lands first in "In progress"
  2. Reload the page
    - expect: Every column keeps the order shown before the reload

#### 5.6. Delete an idea and cancel a delete

**File:** `e2e/ideas/editing.spec.mjs`

**Steps:**
  1. Open an idea, click "Delete idea", then cancel the confirmation
    - expect: The idea is kept
  2. Click "Delete idea" again and confirm
    - expect: The dialog closes and the card disappears

#### 5.7. Members cannot delete others' ideas

**File:** `e2e/ideas/editing.spec.mjs`

**Steps:**
  1. The owner creates a shared idea; a member opens it
    - expect: The member can edit and save it
    - expect: The member's editor has no "Delete idea" button
  2. The member creates an idea; the owner opens it
    - expect: The owner can delete it

### 6. 6. Groups and gallery

**Seed:** `e2e/seed.spec.ts`

#### 6.1. Create, rename and delete a group

**File:** `e2e/ideas/groups.spec.mjs`

**Steps:**
  1. Click "New group"
    - expect: The "New group" dialog has "Name" and a disabled "Save"
  2. Type "Backlog" and save
    - expect: A "Backlog" region appears after "Done"
  3. Use "Actions for Backlog" > "Rename" to rename it "Later"
    - expect: The region is called "Later"
  4. Add an idea to "Later", then "Actions for Later" > "Delete group" and confirm
    - expect: The column is gone and its idea is in "Unassigned"

#### 6.2. Blank group name is refused

**File:** `e2e/ideas/groups.spec.mjs`

**Steps:**
  1. Open "New group" and type only spaces
    - expect: "Save" stays disabled

#### 6.3. Gallery shows the same ideas

**File:** `e2e/ideas/groups.spec.mjs`

**Steps:**
  1. With two ideas, one with an image, click "Gallery"
    - expect: Both show as cards; the one with an image shows its cover
  2. Click a card, then cancel, then click "Board"
    - expect: "Edit idea" opens for that card
    - expect: The columns are back

### 7. 7. Templates

**Seed:** `e2e/seed.spec.ts`

#### 7.1. Empty state and first template with icon and description

**File:** `e2e/ideas/templates.spec.mjs`

**Steps:**
  1. Click "Templates" in the sidebar
    - expect: The URL ends with /ideas/templates
    - expect: "No templates yet" and "Create a template" are shown; there is no search box
  2. Click "Create a template"
    - expect: "Who can see it" shows "Everyone in the workspace"
    - expect: "Save template" is disabled
  3. Fill "Name" with "Customer story", click "Choose an icon" and pick "🙌", fill "Description" with "After a customer call" and "Text" with "How [name] saved time", click "Save template"
    - expect: The icon button reads "Change icon 🙌" before saving
    - expect: A card shows 🙌, "Customer story" and "After a customer call"

#### 7.2. Remove a template's icon

**File:** `e2e/ideas/templates.spec.mjs`

**Steps:**
  1. Edit the template, open the icon picker, click "No icon", save
    - expect: The card shows no icon

#### 7.3. Private template

**File:** `e2e/ideas/templates.spec.mjs`

**Steps:**
  1. Create a template with "Who can see it" set to "Only me"
    - expect: Its card says "Only you"
  2. Edit it
    - expect: "Who can see it" is disabled and says it is set at creation
  3. Sign in as a member
    - expect: The member does not see the template

#### 7.4. Name is required and limits hold

**File:** `e2e/ideas/templates.spec.mjs`

**Steps:**
  1. Open "New template" and type only spaces in "Name"
    - expect: "Save template" stays disabled
  2. Paste 150, 250 and 6,000 characters into "Name", "Description" and "Text"
    - expect: They keep 120, 200 and 5,000 characters

#### 7.5. Search by name, description or text

**File:** `e2e/ideas/templates.spec.mjs`

**Steps:**
  1. Create "Launch thread" (text "1/ We shipped") and "Customer story" (description "After a customer call"); type "customer call" in the search
    - expect: Only "Customer story" is listed
  2. Type "shipped", then "zzz", then "CUSTÓMER"
    - expect: "shipped" lists only "Launch thread"
    - expect: "zzz" shows the no-match message
    - expect: "CUSTÓMER" still finds "Customer story"

#### 7.6. Edit survives a reload and moves to the top

**File:** `e2e/ideas/templates.spec.mjs`

**Steps:**
  1. Edit the older template's text, save and reload
    - expect: The change is kept and that template is listed first

#### 7.7. Use a template as an idea

**File:** `e2e/ideas/templates.spec.mjs`

**Steps:**
  1. Click "Use Launch thread as an idea"
    - expect: The browser goes to the board
    - expect: A new idea "Launch thread" with the template text is in "Unassigned"
    - expect: The template is unchanged
  2. Go back and double-click "Use Launch thread as an idea"
    - expect: Exactly one more idea is created

#### 7.8. Delete a template; members cannot delete others'

**File:** `e2e/ideas/templates.spec.mjs`

**Steps:**
  1. As a member, open the owner's shared template
    - expect: The member can edit it but has no delete action
  2. As the owner, delete it and confirm
    - expect: The card disappears
