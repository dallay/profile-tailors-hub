import { computed, ref } from 'vue';

function savedLanguage() {
    try {
        return typeof window !== 'undefined' && window.localStorage.getItem('language') === 'es';
    } catch {
        return false;
    }
}

export const spanish = ref(savedLanguage());
export const language = computed(() => (spanish.value ? 'es' : 'en'));

export function t(en: string, es: string) {
    return spanish.value ? es : en;
}

export function setLanguage(value: 'en' | 'es') {
    spanish.value = value === 'es';
    if (typeof document !== 'undefined') document.documentElement.lang = value;
    try {
        window.localStorage.setItem('language', value);
    } catch {
        return;
    }
}

export function changeLanguage() {
    setLanguage(spanish.value ? 'en' : 'es');
}

if (typeof document !== 'undefined') document.documentElement.lang = t('en', 'es');
