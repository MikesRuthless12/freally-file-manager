/// <reference types="svelte" />
/// <reference types="vite/client" />

// Mirrors `apps/freally-ui/src/vite-env.d.ts`. Without it `svelte-check`
// rejects `import.meta.env.BASE_URL` with "Property 'env' does not exist
// on type 'ImportMeta'" — which is the type the app needs to build a URL
// that works both at the bundle root (Tauri) and under the Pages
// subpath (the deployed PWA).
