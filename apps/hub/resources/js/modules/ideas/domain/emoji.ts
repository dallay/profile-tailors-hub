/**
 * A short emoji set by theme, for a template's icon and for writing ideas: enough to mark a format
 * or set a tone without shipping a full emoji catalogue. Theme names are message keys under
 * `ideas.emoji`.
 */
export const emojiThemes = {
    writing: ['📝', '✍️', '💡', '📌', '🧵', '📣', '💬', '❓', '✅', '👉'],
    work: ['🚀', '📈', '🎯', '🛠️', '📦', '🧪', '📊', '🗓️', '⏱️', '💼'],
    people: ['👋', '🙌', '👏', '🤝', '❤️', '🎉', '🙏', '⭐', '😊', '🤔'],
    learning: ['📚', '🎓', '🧠', '🔍', '📖', '🎙️', '🎬', '📸', '🧩', '🗺️'],
    nature: ['🌱', '🌍', '☀️', '🌙', '🔥', '⚡', '🌊', '🍀', '🌸', '❄️'],
} as const;

export type EmojiTheme = keyof typeof emojiThemes;

export const emojiThemeNames = Object.keys(emojiThemes) as EmojiTheme[];
