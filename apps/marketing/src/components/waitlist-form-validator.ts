// Client-side email validation mirrors the backend EmailAddress grammar.
export function isValidEmail(value: string): boolean {
    const trimmed = value.trim();
    if (trimmed.length === 0 || trimmed.length > 320 || /\s/.test(trimmed)) {
        return false;
    }

    const at = trimmed.indexOf("@");
    if (at <= 0 || at !== trimmed.lastIndexOf("@")) {
        return false;
    }

    const domain = trimmed.slice(at + 1);
    // Match a dot with at least one character on either side, without backtracking.
    const interiorDot = domain.indexOf(".", 1);
    return interiorDot !== -1 && interiorDot < domain.length - 1;
}
