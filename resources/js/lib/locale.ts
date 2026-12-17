import { ref } from 'vue';

export const spanish = ref(typeof window !== 'undefined' && localStorage.getItem('language') === 'es');
export function t(en: string, es: string) {
    return spanish.value ? es : en;
}
export function changeLanguage() {
    spanish.value = !spanish.value;
    document.documentElement.lang = t('en', 'es');
    localStorage.setItem('language', document.documentElement.lang);
}

if (typeof document !== 'undefined') document.documentElement.lang = t('en', 'es');
