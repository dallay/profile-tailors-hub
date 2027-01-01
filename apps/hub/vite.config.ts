import * as fs from 'node:fs';
import { recentUpdates } from './resources/changelog';
import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import vue from '@vitejs/plugin-vue';
import laravel from 'laravel-vite-plugin';
import { fileURLToPath } from 'node:url';
import { defineConfig, lazyPlugins } from 'vite-plus';

export default defineConfig({
    define: { __HUB_UPDATES__: JSON.stringify({ en: recentUpdates('en', fs), es: recentUpdates('es', fs) }) },
    lint: {
        ignorePatterns: ['public/**', 'bootstrap/ssr/**', 'storage/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        // Golden files are compared byte for byte with the renderer's output.
        ignorePatterns: ['**/*.md', '**/*.toml', 'resources/views/**', 'tests/fixtures/**'],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.ts',
            refresh: ['resources/views/**'],
            // The Rust server uses HTTP by default.
            detectTls: false,
        }),
        inertia(),
        vue(),
        tailwindcss(),
    ]),
    resolve: {
        alias: {
            '@': fileURLToPath(new URL('./resources/js', import.meta.url)),
        },
    },
    server: {
        host: process.env.VITE_HOST || 'localhost',
        hmr: { host: process.env.VITE_HMR_HOST || 'localhost' },
        port: 9893,
        strictPort: true,
        // The app writes to storage/ and Cargo to target/: neither is a change to the frontend.
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
});
