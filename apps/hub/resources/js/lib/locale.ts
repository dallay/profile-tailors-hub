import { computed } from 'vue';

import { i18n } from '../shared/i18n/i18n';
import type { Locale } from '../shared/i18n/locales';
import { storePreference } from './preferences';

/** The reader's language, shared with vue-i18n so both kinds of copy switch together. */
export const language = computed(() => i18n.global.locale.value as Locale);

/**
 * Copy written inline in English and Spanish, from before the app used message files. New copy
 * goes in its feature's `i18n/<locale>.json` and is read with vue-i18n's `t('feature.key')`.
 */
export function t(en: string, es: string) {
    return language.value === 'es' ? es : en;
}

export function setLanguage(value: Locale) {
    i18n.global.locale.value = value;
    if (typeof document !== 'undefined') document.documentElement.lang = value;
    storePreference('language', value);
}
