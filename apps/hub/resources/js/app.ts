import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/vue3';
import type { DefineComponent } from 'vue';
import { initializeTheme } from '@/lib/theme';
import { i18n } from '@/shared/i18n';
import { pagePath } from '@/shared/pages';

initializeTheme();

const pages = import.meta.glob<DefineComponent>(['./pages/**/*.vue', './modules/*/presentation/pages/**/*.vue'], {
    import: 'default',
});

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#F53003',
    },
    resolve: async (name) => {
        const page = pages[`./${pagePath(name)}`];
        if (!page) throw new Error(`Page not found: ${name}`);
        return page();
    },
    withApp: (app) => {
        app.use(i18n);
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
