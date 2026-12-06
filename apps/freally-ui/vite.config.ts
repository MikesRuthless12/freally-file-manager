import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";

const host = process.env.TAURI_DEV_HOST;

// Single source of truth for the app version on the frontend side.
// `package.json` is bumped in lockstep with `Cargo.toml` and
// `tauri.conf.json` at release time, so reading it here removes the
// class of bug where a hardcoded version silently rots: the offload
// wizard shipped `freallyRelease: "v1.0.0"` against a 0.22.0 workspace (the workspace is 1.0.0 now),
// which rendered a cloud-init template pointing at a release artifact
// that does not exist — the VM boots, fails to download the binary, and
// self-destructs an hour later having done nothing.
const pkgVersion: string = createRequire(import.meta.url)("./package.json").version;

// https://vite.dev/config/
export default defineConfig(async () => ({
  plugins: [svelte()],

  define: {
    __APP_VERSION__: JSON.stringify(pkgVersion),
  },

  // Tauri prefers a fixed port and clean output.
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host ? { protocol: "ws", host, port: 1421 } : undefined,
    watch: { ignored: ["**/src-tauri/**"] },
    fs: {
      // The vendored CentralPanel lives at `vendor/freally-central/`, two
      // levels above this app, and its `.ftl` locales are pulled in with
      // `?raw`. Vite 6.4.3 — the patch for the `server.fs` advisory —
      // tightened the default allow-list to the project root, so those
      // reads started failing with "Denied ID …/ar.ftl?raw".
      //
      // Widening to the repo root restores exactly the access that
      // already existed, and no more: this is a dev-server and test-time
      // setting, absent from the production build, which inlines these
      // files at bundle time.
      allow: [fileURLToPath(new URL("../..", import.meta.url))],
    },
  },

  // Expose only `VITE_` and `TAURI_ENV_*` to the frontend.
  envPrefix: ["VITE_", "TAURI_ENV_*"],

  build: {
    target:
      process.env.TAURI_ENV_PLATFORM === "windows" ? "chrome105" : "safari13",
    minify: !process.env.TAURI_ENV_DEBUG ? "esbuild" : false,
    sourcemap: !!process.env.TAURI_ENV_DEBUG,
    // Phase 28 — the Drop Stack lives in its own Tauri window.
    // Multi-page entry so Vite emits both `index.html` (main) and
    // `dropstack.html` (stack) into `dist/`.
    rollupOptions: {
      input: {
        main: "index.html",
        dropstack: "dropstack.html",
        // The paste chooser's own small window (a paste from Explorer).
        pasteChooser: "paste-chooser.html",
        // The copy chain's panels: one small window per copy from Explorer (17.5aj).
        chain: "chain.html",
        // The Freally intro's own transparent window (src/splash/).
        splash: "splash.html",
      },
    },
  },
}));
