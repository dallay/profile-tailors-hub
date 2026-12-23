import { beforeEach, describe, expect, it } from "vitest";
import { bindIdeaPreview } from "./idea-preview";

describe("bindIdeaPreview", () => {
  beforeEach(() => {
    document.body.innerHTML = `
      <section data-idea-demo>
        <form data-idea-demo-form data-idea-demo-added="Added to Thursday." class="invisible">
          <label for="idea">Your idea</label>
          <input id="idea" data-idea-demo-input required maxlength="100" />
          <button type="submit">Add to the week</button>
          <p data-idea-demo-note role="status">This stays in the preview.</p>
        </form>
        <p data-idea-demo-slot role="status">Your idea will appear here.</p>
      </section>
    `;
  });

  it("puts the submitted idea into the calendar without navigating", () => {
    const form = document.querySelector<HTMLFormElement>("[data-idea-demo-form]");
    const input = document.querySelector<HTMLInputElement>("[data-idea-demo-input]");
    const note = document.querySelector<HTMLElement>("[data-idea-demo-note]");
    const slot = document.querySelector<HTMLElement>("[data-idea-demo-slot]");
    if (!form || !input || !note || !slot) throw new Error("Idea demo fixture is incomplete");

    bindIdeaPreview(document);
    input.value = "A note from this week";
    const event = new Event("submit", { bubbles: true, cancelable: true });
    form.dispatchEvent(event);

    expect(event.defaultPrevented).toBe(true);
    expect(slot.textContent).toBe("A note from this week");
    expect(note.textContent).toBe("Added to Thursday.");
    expect(form.classList.contains("invisible")).toBe(false);
  });

  it("hides the form again when its preview is unbound", () => {
    const form = document.querySelector<HTMLFormElement>("[data-idea-demo-form]");
    if (!form) throw new Error("Idea demo form is missing");

    const unbind = bindIdeaPreview(document);
    expect(form.classList.contains("invisible")).toBe(false);

    unbind();

    expect(form.classList.contains("invisible")).toBe(true);
  });

  it("renders entered markup as plain text", () => {
    const form = document.querySelector<HTMLFormElement>("[data-idea-demo-form]");
    const input = document.querySelector<HTMLInputElement>("[data-idea-demo-input]");
    const slot = document.querySelector<HTMLElement>("[data-idea-demo-slot]");
    if (!form || !input || !slot) throw new Error("Idea demo fixture is incomplete");

    bindIdeaPreview(document);
    input.value = "<img src=x onerror=alert(1)>";
    form.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true }));

    expect(slot.textContent).toBe("<img src=x onerror=alert(1)>");
    expect(slot.querySelector("img")).toBeNull();
  });

  it("does not replace the calendar slot with a blank idea", () => {
    const form = document.querySelector<HTMLFormElement>("[data-idea-demo-form]");
    const input = document.querySelector<HTMLInputElement>("[data-idea-demo-input]");
    const slot = document.querySelector<HTMLElement>("[data-idea-demo-slot]");
    if (!form || !input || !slot) throw new Error("Idea demo fixture is incomplete");

    bindIdeaPreview(document);
    input.value = "   ";
    form.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true }));

    expect(slot.textContent).toBe("Your idea will appear here.");
  });
});