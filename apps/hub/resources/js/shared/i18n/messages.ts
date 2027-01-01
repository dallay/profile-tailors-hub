import type { Locale } from './locales';

export type MessageTree = { [key: string]: string | MessageTree };

/**
 * Files under `modules/<module>/presentation/i18n/<locale>.json` become the `<module>` namespace, and
 * `shared/i18n/messages/<locale>.json` becomes `common`, so a key reads as `auth.login.title`.
 */
export function collectMessages(
    files: Record<string, { default: MessageTree }>,
    locales: readonly Locale[],
): Record<Locale, MessageTree> {
    const messages = Object.fromEntries(locales.map((locale) => [locale, {}])) as Record<Locale, MessageTree>;
    for (const [path, file] of Object.entries(files)) {
        const match =
            /\/modules\/([a-z][a-z-]*)\/presentation\/i18n\/([a-z]{2})\.json$/.exec(path) ??
            /\/shared\/i18n\/messages\/()([a-z]{2})\.json$/.exec(path);
        if (!match) throw new Error(`Unexpected message file: ${path}`);
        const [, module, locale] = match;
        if (!(locale in messages)) throw new Error(`${path} is for a locale the app does not ship.`);
        messages[locale as Locale][module || 'common'] = file.default;
    }
    return messages;
}
