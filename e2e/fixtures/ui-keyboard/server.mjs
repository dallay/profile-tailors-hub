import {mkdtemp, rm} from "node:fs/promises";
import {createRequire} from "node:module";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath, pathToFileURL} from "node:url";

// Resolve the Hub's existing Vite/Vue toolchain without adding root dependencies.
const hub = fileURLToPath(new URL("../../../apps/hub/", import.meta.url));
const requireHub = createRequire(join(hub, "package.json"));
const load = (name) => import(pathToFileURL(requireHub.resolve(name)).href);

export async function startKeyboardFixture() {
    const cacheDir = await mkdtemp(join(tmpdir(), "pt-keyboard-vite-"));
    const root = fileURLToPath(new URL("../../../", import.meta.url));
    let server;
    try {
        const [{createServer}, {default: vue}, {default: tailwindcss}] = await Promise.all([
            load("vite"), load("@vitejs/plugin-vue"), load("@tailwindcss/vite"),
        ]);
        server = await createServer({
            configFile: false,
            root,
            cacheDir,
            plugins: [vue(), tailwindcss()],
            resolve: {
                alias: [
                    {find: "@", replacement: join(hub, "resources/js")},
                    {find: /^vue$/, replacement: requireHub.resolve("vue/dist/vue.esm-bundler.js")},
                ]
            },
            optimizeDeps: {entries: ["e2e/fixtures/ui-keyboard/index.html"]},
            server: {
                host: "127.0.0.1", port: 0, strictPort: true,
                watch: {ignored: ["**/storage/**", "**/target/**"]},
            },
        });
        await server.listen();
        return {
            url: `http://127.0.0.1:${server.httpServer.address().port}/e2e/fixtures/ui-keyboard/index.html`,
            async close() {
                try {
                    await server.close();
                } finally {
                    await rm(cacheDir, {recursive: true, force: true});
                }
            },
        };
    } catch (error) {
        try {
            await server?.close();
        } finally {
            await rm(cacheDir, {recursive: true, force: true});
        }
        throw error;
    }
}
