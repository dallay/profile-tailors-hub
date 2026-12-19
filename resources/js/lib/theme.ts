import { computed, nextTick, ref } from 'vue';

export type ThemeMode = 'light' | 'dark' | 'system';

const storageKey = 'theme';
const mode = ref<ThemeMode>('system');
const systemDark = ref(false);
export const themeMode = computed(() => mode.value);
export const dark = computed(() => mode.value === 'dark' || (mode.value === 'system' && systemDark.value));

let initialized = false;
let activeTransition: ViewTransition | undefined;
let themeRevision = 0;

function parseMode(value: string | null): ThemeMode {
    return value === 'light' || value === 'dark' ? value : 'system';
}

function renderTheme() {
    const root = document.documentElement;
    root.classList.toggle('dark', dark.value);
    root.style.colorScheme = dark.value ? 'dark' : 'light';
}

export function initializeTheme() {
    if (initialized || typeof window === 'undefined') return;
    initialized = true;
    const system = window.matchMedia('(prefers-color-scheme: dark)');
    systemDark.value = system.matches;
    try {
        mode.value = parseMode(window.localStorage.getItem(storageKey));
    } catch {
        // Follow the system even if persistence is unavailable.
    }
    renderTheme();

    system.addEventListener('change', (event) => {
        systemDark.value = event.matches;
        if (mode.value === 'system') renderTheme();
    });
    window.addEventListener('storage', (event) => {
        if (event.key !== null && event.key !== storageKey) return;
        themeRevision += 1;
        activeTransition?.skipTransition();
        mode.value = parseMode(event.newValue);
        renderTheme();
    });
}

export function setTheme(value: ThemeMode) {
    if (typeof window === 'undefined') return;
    const revision = ++themeRevision;
    const apply = () => {
        if (revision !== themeRevision) return;
        mode.value = value;
        renderTheme();
        try {
            if (value === 'system') window.localStorage.removeItem(storageKey);
            else window.localStorage.setItem(storageKey, value);
        } catch {
            // Keep the new preference for this tab.
        }
    };

    const nextDark = value === 'dark' || (value === 'system' && systemDark.value);
    if (activeTransition) {
        activeTransition.skipTransition();
        apply();
        return;
    }
    if (
        nextDark === dark.value ||
        !document.startViewTransition ||
        window.matchMedia('(prefers-reduced-motion: reduce)').matches
    ) {
        apply();
        return;
    }

    const root = document.documentElement;
    root.setAttribute('data-theme-transition', '');
    try {
        const transition = document.startViewTransition(async () => {
            apply();
            await nextTick();
        });
        activeTransition = transition;
        const cleanUp = () => {
            if (activeTransition !== transition) return;
            activeTransition = undefined;
            root.removeAttribute('data-theme-transition');
        };
        // A hidden tab or interrupted navigation can skip the animation.
        void transition.ready.catch(() => {});
        void transition.finished.then(cleanUp, cleanUp);
    } catch {
        root.removeAttribute('data-theme-transition');
        apply();
    }
}
