export function bindIdeaPreview(root: ParentNode): () => void {
    const form = root.querySelector<HTMLFormElement>("[data-idea-demo-form]");
    const input = form?.querySelector<HTMLInputElement>("[data-idea-demo-input]");
    const note = form?.querySelector<HTMLElement>("[data-idea-demo-note]");
    const slot = root.querySelector<HTMLElement>("[data-idea-demo-slot]");
    if (!form || !input || !slot) return () => {
    };

    const handleSubmit = (event: SubmitEvent) => {
        event.preventDefault();
        const idea = input.value.trim();
        if (!idea) {
            input.focus();
            return;
        }

        slot.textContent = idea;
        const addedMessage = form.dataset.ideaDemoAdded;
        if (note && addedMessage) note.textContent = addedMessage;
        form.reset();
    };

    form.addEventListener("submit", handleSubmit);
    form.classList.remove("invisible");

    return () => {
        form.removeEventListener("submit", handleSubmit);
        form.classList.add("invisible");
    };
}