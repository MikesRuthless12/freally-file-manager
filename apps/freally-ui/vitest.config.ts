import { defineConfig } from "vitest/config";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";

// The build's version, as `vite.config.ts` defines it for the app.
const pkgVersion: string = createRequire(import.meta.url)("./package.json").version;

// Unit-test harness (File Manager ships only Playwright e2e otherwise). Used by
// the "More Freally apps" embed smoke — proves the vendored panel renders and
// localizes through the Fluent i18n bridge. Not wired into CI.
export default defineConfig({
  plugins: [svelte({ hot: false })],
  define: {
    __APP_VERSION__: JSON.stringify(pkgVersion),
  },
  server: {
    fs: {
      // The vendored panel is at repo-root `vendor/`, outside this
      // project, and its `.ftl` locales are read with `?raw`. Vite 6.4.3
      // — the patch for the `server.fs` advisory — narrowed the default
      // allow-list to the project root, so those reads began failing with
      // "Denied ID …/ar.ftl?raw" and took the embed smoke with them.
      //
      // This restores exactly the reach the suite already had. Test-time
      // only: the production bundle inlines these at build time and never
      // serves them.
      allow: [fileURLToPath(new URL("../..", import.meta.url))],
    },
  },
  test: {
    environment: "jsdom",
    include: ["tests/unit/**/*.test.ts"],
    globals: false,
    setupFiles: ["./tests/unit/setup.ts"],
  },
  resolve: {
    conditions: ["browser"],
    // The vendored panel is out-of-tree (repo-root vendor/); dedupe forces its
    // bare imports onto this project's single installed copy.
    dedupe: ["react", "react-dom", "@tauri-apps/api"],
    alias: {
      "@freally/central-panel": fileURLToPath(
        new URL("../../vendor/freally-central/ui/src/panel", import.meta.url),
      ),
    },
  },
  esbuild: { jsx: "automatic", jsxImportSource: "react" },
});
