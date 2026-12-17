import { ref } from 'vue';

function savedTheme() {
    try {
        return typeof window !== 'undefined' && window.localStorage.getItem('theme') === 'dark';
    } catch {
        return false;
    }
}

export const dark = ref(savedTheme());

function applyTheme(value: boolean) {
    dark.value = value;
    if (typeof document === 'undefined') return;
    document.documentElement.classList.toggle('dark', value);
    document.documentElement.style.colorScheme = value ? 'dark' : 'light';
}

export function setTheme(value: 'light' | 'dark') {
    applyTheme(value === 'dark');
    try {
        window.localStorage.setItem('theme', value);
    } catch {
        return;
    }
}

export function toggleTheme() {
    setTheme(dark.value ? 'light' : 'dark');
}

if (typeof document !== 'undefined') applyTheme(dark.value);
