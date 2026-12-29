import {resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {getViteConfig} from "astro/config";
import {defineConfig} from "vitest/config";

const root = fileURLToPath(new URL(".", import.meta.url));

export default getViteConfig(defineConfig({
    test: {environment: "jsdom"},
    define: {
        __APP_VERSION__: JSON.stringify("0.2.13"),
        __GIT_SHA__: JSON.stringify("c3d4e5f"),
        __BUILD_TIME__: JSON.stringify("2026-09-18T16:00:00.000Z"),
    },
    resolve: {
        alias: {
            "@": resolve(root, "src"),
            "@components": resolve(root, "src/components"),
            "@layouts": resolve(root, "src/layouts"),
            "@i18n": resolve(root, "src/i18n"),
            "@pages": resolve(root, "src/pages"),
            "@styles": resolve(root, "src/styles"),
            "@shared/assets": resolve(root, "../../shared/assets"),
        },
    },
}));
