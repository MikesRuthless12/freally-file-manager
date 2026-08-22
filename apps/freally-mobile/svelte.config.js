// Mirrors `apps/freally-ui/svelte.config.js`. Its absence here is why
// `pnpm build` failed at its own `svelte-check &&` gate with "No Svelte
// configuration found in vite config": svelte-check resolves the
// preprocessor through this file, and without it every `.svelte` file
// reported the same error. The app could still be built by calling
// `vite build` directly, which is presumably how it was ever bundled —
// and is consistent with it never having been deployed.
import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";

export default {
  preprocess: vitePreprocess(),
};
