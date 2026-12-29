/** Every language the app ships. Adding one means a `<code>.json` beside each existing message file. */
export const LOCALES = ['en', 'es'] as const;
export type Locale = (typeof LOCALES)[number];
export const FALLBACK_LOCALE: Locale = 'en';

export function isLocale(value: unknown): value is Locale {
    return LOCALES.includes(value as Locale);
}
