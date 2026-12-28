# Newsletter structured content

- **Status:** Accepted for slice P0-3 of `docs/evidence/newsletter-core-sdd.md`, under decision D2 (approved by the
  maintainer on 2026-12-24, design direction only). This record is reviewed with
  the pull request that implements it.
- **Scope:** the body of a newsletter issue (`newsletter_campaigns`). Templates and welcome
  sequence emails keep plain text in this slice.

## Context

An issue body is a plain-text string of at most 100,000 UTF-8 bytes. Delivery sends it as the
text part of the message with an unsubscribe footer (`src/newsletters/delivery.rs`), the dashboard
shows its first line, and sequences copy template text into it. D2 asks for a structured,
versioned block document that preserves every existing text body, with an ADR before any new
dependency.

## Decisions

### 1. A versioned JSON document with a closed set of blocks

```json
{ "version": 1, "blocks": [ { "type": "paragraph", "text": "Hello" } ] }
```

Version 1 blocks:

| Type        | Fields                                                         |
|-------------|----------------------------------------------------------------|
| `paragraph` | `text`                                                         |
| `heading`   | `level` (2 or 3), `text`                                       |
| `list`      | `ordered` (boolean), `items` (1 to 50 strings)                 |
| `quote`     | `text`                                                         |
| `code`      | `text`                                                         |
| `divider`   | none                                                           |
| `image`     | `src` (an `https` URL), `alt` (required), `caption` (optional) |
| `link`      | `label`, `href` (`https` or `mailto`)                          |
| `button`    | `label`, `href` (`https` or `mailto`)                          |

Text is plain text: no inline HTML, Markdown or marks. A document holds 1 to 200 blocks. An
unknown `version`, block `type` or field, an empty text, a control character other than a line
break or tab, or any other URL scheme is rejected with 422 before anything is saved. There is no
script, iframe, audio, video or embed block, so none can be expressed. Inline marks (bold, italic,
inline links) are left for a later version; a new version is added by teaching the renderer to
read it, and old versions stay readable.

### 2. Storage keeps the plain-text body for every reader

`newsletter_campaigns` gains:

- `body_format TEXT NOT NULL DEFAULT 'text'`, either `text` or `blocks`;
- `body_document JSONB`, present exactly when the format is `blocks`.

Existing rows become `text` with no document. Their `body` is not read, rewritten or converted:
legacy text stays byte for byte what it was. For a `blocks` issue the server also stores the
rendered plain text in `body`, so delivery, the dashboard, and anything else that reads `body`
keeps working unchanged. A trigger refuses an update that changes `body` on a `blocks` row without
also changing the document, so code that predates this change cannot edit the text and leave a
stale document behind.

### 3. One server renderer, no new dependency

`src/newsletters/content.rs` validates a document and renders it two ways:

- **plain text**, deterministic, used for `body` and the text part of the message;
- **email HTML**, table based with inline styles and every text escaped, used for the preview and
  the size estimate.

The size estimate is the rendered HTML in UTF-8 bytes. A document whose HTML exceeds 100,000
bytes is rejected with 422, which keeps it below the roughly 102 KB at which some mail clients are
commonly reported to clip a message. No claim is made about how every mail client renders it.

Delivery is unchanged in this slice: it still sends the text part only. Sending the HTML part
changes what the provider receives and both mail transports, so it is its own reviewed slice after
the review and confirmation step (P0-4).

### 4. The editor uses the components already installed

The block editor is built from the installed shadcn-vue inputs, text areas, selects and buttons:
one form row per block, with controls to add, move and remove blocks. Text areas and inputs accept
only plain text, so pasted content arrives as text and no HTML parser or clipboard sanitizer is
needed on the client; the server validates everything again.

Rich-text editors such as Tiptap or ProseMirror were considered. They add a dependency and inline
formatting that version 1 does not store, so they are not adopted now. If a later version adds
inline marks, a new ADR weighs that dependency.

### 5. Conversion is explicit and one way

A text issue stays text until its author chooses **Use blocks**. That turns each paragraph
separated by a blank line into a paragraph block, in the editor, and nothing changes on the server
until the author saves. Turning a `blocks` issue back into text would drop its structure, so the
server rejects it with 422 and the editor does not offer it.

## Temporary SonarCloud setting

The golden fixture `apps/hub/tests/fixtures/newsletter-content/letter.html` must equal the
renderer's output byte for byte. The renderer declares `lang="und"` because a publication has no
language yet, and SonarCloud's rule `Web:S5254` does not accept that as a valid language. On
2026-12-24 at 20:08 CET the maintainer approved, and an administrator saved, one project-level
entry in SonarCloud under **Administration → General Settings → Analysis scope → Issues → Ignore
Issues on Multiple Criteria**: rule key `Web:S5254` with the exact path above, without wildcards.

- **Scope:** that rule on that one test fixture. Every other rule still applies to the fixture,
  the rule still applies to every other file, and the quality gate is unchanged.
- **Why not in the repository:** `.sonarcloud.properties` does not support issue exclusions under
  automatic analysis. An entry added there in PR #79 had no effect and was reverted.
- **Removal:** the publication language slice ([ADR](newsletter-publication-language.md)) regenerated the fixture with
  `lang="en"`. Once that
  slice is merged and the analysis of `main` passes `Web:S5254` on the fixture without this entry,
  a maintainer removes the entry in SonarCloud.

## Rollback

`database/rollbacks/newsletter_structured_content.sql` drops the two columns and the trigger, and
deletes this migration's ledger row so a later deploy applies it again. It refuses when any issue
is stored as `blocks`, when a later migration is recorded, or when the migration is not recorded.
Once a `blocks` issue exists, roll forward: reverting only the code keeps sending each issue's
plain text, because `body` always holds it.

## Consequences

- Issue bodies can be structured without a new dependency, and nothing that reads `body` changes.
- HTML email is previewed but not yet sent; the next slices add the review step and the HTML part.
- Templates and sequence emails stay plain text until a later slice extends the same document to
  them.
- The trigger compares the document, not the text. A later change to how plain text is rendered
  would give an unchanged document a new `body`, so that change must also update the trigger or
  re-render stored bodies in its own migration.
- The issue list carries each draft's document as well as its text, so a page of 50 drafts can be
  about twice the size it was.
