import { computed, nextTick, ref } from 'vue';
import { storePreference } from './preferences';

export type ThemeMode = 'light' | 'dark' | 'system';

const storageKey = 'theme';
const mode = ref<ThemeMode>('system');
const systemDark = ref(false);
export const themeMode = computed(() => mode.value);
export const dark = computed(() => mode.value === 'dark' || (mode.value === 'system' && systemDark.value));

let initialized = false;
let activeTransition: ViewTransition | undefined;
let themeRevision = 0;
let requestedMode: ThemeMode = 'system';

function parseMode(value: string | null | undefined): ThemeMode {
    return value === 'light' || value === 'dark' ? value : 'system';
}

function renderTheme() {
    const root = document.documentElement;
    root.dataset.themeMode = mode.value;
    root.classList.toggle('dark', dark.value);
    root.style.colorScheme = dark.value ? 'dark' : 'light';
}

export function initializeTheme() {
    if (initialized || typeof window === 'undefined') return;
    initialized = true;
    const system = window.matchMedia('(prefers-color-scheme: dark)');
    systemDark.value = system.matches;
    requestedMode = parseMode(document.documentElement.dataset.themeMode);
    mode.value = requestedMode;
    renderTheme();

    system.addEventListener('change', (event) => {
        systemDark.value = event.matches;
        if (mode.value === 'system') renderTheme();
    });
    window.addEventListener('storage', (event) => {
        if (event.key !== null && event.key !== storageKey) return;
        let storedMode: ThemeMode;
        try {
            const storage = window.localStorage;
            if (event.storageArea !== storage) return;
            // Another tab or a newer local choice can write again before this event is delivered.
            storedMode = parseMode(storage.getItem(storageKey));
        } catch {
            return;
        }
        if (storedMode === requestedMode) return;
        requestedMode = storedMode;
        themeRevision += 1;
        activeTransition?.skipTransition();
        mode.value = storedMode;
        renderTheme();
    });
}

export function setTheme(value: ThemeMode) {
    if (typeof window === 'undefined') return;
    const revision = ++themeRevision;
    requestedMode = value;
    // Publish the choice now; the view transition may delay rendering it.
    storePreference('theme', value);
    const apply = () => {
        if (revision !== themeRevision) return;
        mode.value = value;
        renderTheme();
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
