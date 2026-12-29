import { createI18n } from 'vue-i18n';
import { FALLBACK_LOCALE, isLocale } from './locales';

// The root view decides the language before the app loads, from the reader's stored choice or
// their browser, and writes it to `<html lang>`.
const initial = typeof document !== 'undefined' ? document.documentElement.lang : FALLBACK_LOCALE;

export const i18n = createI18n({
    legacy: false,
    locale: isLocale(initial) ? initial : FALLBACK_LOCALE,
    fallbackLocale: FALLBACK_LOCALE,
    missingWarn: import.meta.env?.DEV ?? false,
    fallbackWarn: false,
});
