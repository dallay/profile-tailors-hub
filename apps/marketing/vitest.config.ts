import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

const root = fileURLToPath(new URL(".", import.meta.url));

export default defineConfig({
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
});