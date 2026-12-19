import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/vue3';
import { initializeTheme } from '@/lib/theme';

initializeTheme();

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#F53003',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
