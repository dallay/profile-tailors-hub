import { computed, ref } from 'vue';

import { storePreference } from './preferences';

export const spanish = ref(typeof document !== 'undefined' && document.documentElement.lang === 'es');
export const language = computed(() => (spanish.value ? 'es' : 'en'));

export function t(en: string, es: string) {
    return spanish.value ? es : en;
}

export function setLanguage(value: 'en' | 'es') {
    spanish.value = value === 'es';
    if (typeof document !== 'undefined') document.documentElement.lang = value;
    storePreference('language', value);
}
