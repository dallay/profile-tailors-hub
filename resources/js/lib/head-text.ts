// Inertia serializes its explicit Head slot as HTML. Escape text before putting it in <title>.
export function escapeHeadText(text: string): string {
    return text.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;');
}
