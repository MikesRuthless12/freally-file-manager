import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";
import { VitePWA } from "vite-plugin-pwa";

/** Where the built app will be served from.
 *
 *  The Tauri wrapper loads it from the bundle root, so `/` is right there
 *  and stays the default. Serving the PWA over the web needs the real
 *  subpath instead: GitHub Pages puts the site under
 *  `/freally-file-manager/`, and asset URLs, the service-worker scope and
 *  the manifest's `start_url` all have to agree with it or the browser
 *  refuses to treat the page as installable.
 *
 *      PWA_BASE=/freally-file-manager/mobile/ npm run build
 */
const base = process.env.PWA_BASE ?? "/";

export default defineConfig({
  base,
  plugins: [
    svelte(),
    VitePWA({
      registerType: "autoUpdate",
      includeAssets: [
        "icons/icon-32.png",
        "icons/icon-64.png",
        "icons/icon-128.png",
        "icons/icon-192.png",
        "icons/icon-512.png",
      ],
      manifest: {
        name: "Freally File Manager",
        short_name: "Freally File Manager",
        description:
          "Mobile companion for Freally File Manager — connect over PeerJS WebRTC to drive copy/move/sync/secure-delete jobs running on your desktop.",
        theme_color: "#3b82f6",
        background_color: "#0f172a",
        display: "standalone",
        scope: base,
        start_url: base,
        icons: [
          {
            src: "icons/icon-32.png",
            sizes: "32x32",
            type: "image/png",
          },
          {
            src: "icons/icon-64.png",
            sizes: "64x64",
            type: "image/png",
          },
          {
            src: "icons/icon-128.png",
            sizes: "128x128",
            type: "image/png",
          },
          // Chromium installs a PWA with a 192 icon, and there was none
          // (Gemini's review, B-116).
          {
            src: "icons/icon-192.png",
            sizes: "192x192",
            type: "image/png",
          },
          // Not maskable: the art runs to the edge, and a mask would cut
          // its border and its lock. It was declared "any maskable" (B-116).
          {
            src: "icons/icon-512.png",
            sizes: "512x512",
            type: "image/png",
            purpose: "any",
          },
        ],
      },
    }),
  ],
});
