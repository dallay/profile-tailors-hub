# Newsletter publication language

- **Status:** Proposed. A slice between P0-4 and P0-5 of `docs/evidence/newsletter-core-sdd.md`,
  requested by the maintainer on 2026-12-25 so the email HTML can declare a real language.
- **Scope:** the language a publication's issues are written in, and the `lang` attribute of their
  email HTML. It translates nothing, and it doesn't change the app's own interface language.

## Context

The block renderer (`docs/architecture/newsletter-structured-content.md`) declares
`<html lang="und">`, "undetermined", because publications have no language. Mail apps and screen
readers use the declared language to read the text aloud with the right voice and pronunciation.
SonarCloud's rule `Web:S5254` doesn't accept `und` either, so a temporary, exact SonarCloud setting
ignores that rule on the renderer's golden fixture until this slice lands.

Today the email HTML is used for the preview and the size estimate; deliveries send the plain
text. The HTML part, when a later slice sends it, uses the same renderer and so the same language.

## Decisions

### 1. A nullable language on the publication

`newsletter_publications.language` is `TEXT`, null or one of `en` and `es`, enforced by a check
constraint. These are the app's own locales; adding a language is a reviewed change to the
constraint, the validation and the select.

- **Existing publications get no language.** Nobody chose one for them, so their HTML keeps
  declaring `und` until an owner does. Nothing is inferred from the workspace, the interface
  language or the content.
- **New publications start without one** for the same reason.

### 2. Owners set it with the publication's appearance

The Appearance form gains a "Language of the issues" select: Not set, English, Español. It is saved
with the other appearance fields by the existing owner-only `POST …/publications/{id}/appearance`,
which replaces every field of that form, so choosing "Not set" clears the language. Members see
the form but can't change it (403); another workspace gets 404. Anything else than an empty value,
`en` or `es` is refused with a field error on `language`.

### 3. The renderer declares it

`Document::html(subject, language)` writes the publication's language, or `und` when there is none
or the value isn't one it knows. The preview passes the issue's publication language. The size
limit is checked with `und`, the longest tag the HTML can declare, so it holds for every language.

### 4. Storage and rollback

The migration adds the column and its check, and changes no row.
`database/rollbacks/newsletter_publication_language.sql` drops them only while no publication has
a language, and refuses after a later migration or when this one isn't recorded. Once an owner has
chosen a language, roll forward: dropping the column would lose that choice.

## The temporary SonarCloud setting

The renderer's golden fixture now renders with `en` and declares `lang="en"`. After this slice
merges and the analysis of `main` passes `Web:S5254` on that file without the setting, a maintainer
removes the SonarCloud entry described in `docs/architecture/newsletter-structured-content.md`
(rule `Web:S5254` on `apps/hub/tests/fixtures/newsletter-content/letter.html`). The repository
can't remove it: it lives in the SonarCloud project settings.

## Consequences

- Issues of a publication without a language still declare `und`. The appearance page explains
  what the setting does, and owners choose it there.
- A third language needs a reviewed change to the constraint, the validation and the select.

## Alternatives considered

- **Default existing publications to the workspace's or owner's interface language.** That guesses
  the content's language from the interface's and could declare the wrong one, which is worse for
  screen readers than `und`.
- **Any BCP 47 tag in a text field.** Harder to validate, and nothing in the app could offer or
  check it. Two known values cover the app's locales.
- **Detecting the language from the text.** A heuristic, wrong on short or mixed issues, and a new
  dependency.
