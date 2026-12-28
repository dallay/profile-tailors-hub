// @ts-check
import {defineConfig, envField} from "astro/config";
import sitemap from "@astrojs/sitemap";
import vue from "@astrojs/vue";
import tailwindcss from "@tailwindcss/vite";
import icon from "@dallay/astro-icon";
import {codecovVitePlugin} from "@codecov/vite-plugin";
import {extname, join, resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {copyFileSync, cpSync, createReadStream, existsSync, statSync, writeFileSync} from "node:fs";
import {isSitemapUrl} from "./src/lib/sitemap-policy.ts";
import {computeBuildInfo} from "../../scripts/compute-build-info.mjs";

const SHARED_ASSETS = resolve("../../shared/assets");
const SHARED_WEB_ASSETS = resolve("../../shared/assets/web");

const buildInfo = computeBuildInfo(fileURLToPath(new URL("./package.json", import.meta.url)));
const codecovToken = process.env.CODECOV_TOKEN || undefined;
// Codecov declares support through Vite 6; its plugin also builds with this app's Vite 8.
const codecovPlugins = /** @type {import('vite').PluginOption[]} */ (
    /** @type {unknown} */ (
        codecovVitePlugin({
            enableBundleAnalysis: Boolean(codecovToken),
            bundleName: "marketing",
            uploadToken: codecovToken,
        })
    )
);

const MIME_TYPES = /** @type {Record<string, string>} */ ({
    ".ico": "image/x-icon",
    ".png": "image/png",
    ".svg": "image/svg+xml",
    ".webp": "image/webp",
});

/** @type {import('vite').Plugin} */
const sharedAssetsPlugin = {
    name: "shared-assets",
    configureServer(server) {
        server.middlewares.use((req, res, next) => {
            const filePath = join(SHARED_WEB_ASSETS, req.url ?? "");
            if (!req.url?.includes("..") && existsSync(filePath) && statSync(filePath).isFile()) {
                const ext = extname(filePath);
                res.setHeader("Content-Type", MIME_TYPES[ext] ?? "application/octet-stream");
                createReadStream(filePath).pipe(res);
                return;
            }
            next();
        });
    },
    closeBundle() {
        cpSync(SHARED_WEB_ASSETS, "dist", {recursive: true});
        writeFileSync(join("dist", "version.json"), `${JSON.stringify(buildInfo, null, 2)}\n`, "utf8");
    },
};

export default defineConfig({
    site: "https://profiletailors.com",

    env: {
        schema: {
            AHREFS_ANALYTICS_KEY: envField.string({
                context: "client",
                access: "public",
                optional: true,
            }),
            WAITLIST_ENABLED: envField.boolean({
                context: "client",
                access: "public",
                optional: true,
                default: false,
            }),
            WAITLIST_API_BASE: envField.string({
                context: "client",
                access: "public",
                optional: true,
                default: "",
            }),
        },
    },

    i18n: {
        defaultLocale: "en",
        locales: ["en", "es"],
        routing: {
            prefixDefaultLocale: false,
        },
    },

    server: {
        port: process.env.PORT ? Number.parseInt(process.env.PORT) : 9892,
        host: process.env.HOST || "localhost",
    },

    vite: {
        define: {
            __APP_VERSION__: JSON.stringify(buildInfo.version),
            __GIT_SHA__: JSON.stringify(buildInfo.gitSha),
            __BUILD_TIME__: JSON.stringify(buildInfo.buildTime),
        },
        plugins: [tailwindcss(), sharedAssetsPlugin, ...codecovPlugins],
        resolve: {
            alias: {
                "@shared/assets": SHARED_ASSETS,
            },
        },
        server: {
            strictPort: true,
            watch: {
                usePolling: true,
                interval: 1000,
                ignored: [
                    "**/node_modules/**",
                    "**/.astro/**",
                    "**/bazel-*",
                    "**/.git/**",
                    "**/bazel-out/**",
                    "**/bazel-testlogs/**",
                    "**/bazel-profiletailors.com/**",
                    "**/.cache/**",
                ],
            },
        },
    },

    integrations: [
        icon(),
        vue(),
        sitemap({
            filter: isSitemapUrl,
            i18n: {defaultLocale: "en", locales: {en: "en", es: "es"}},
        }),
        {
            name: "legacy-sitemap-alias",
            hooks: {
                "astro:build:done": ({dir}) => {
                    copyFileSync(new URL("sitemap-index.xml", dir), new URL("sitemap.xml", dir));
                },
            },
        },
    ],
});
