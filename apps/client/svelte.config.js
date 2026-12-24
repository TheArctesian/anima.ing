import adapter from '@sveltejs/adapter-static';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';

// The web client's build is named for the release, so the notice of a new build can give it (UPD-016, R-895).
const buildVersion = process.env.ANIMA_ANDROID_BUILD_VERSION || process.env.ANIMA_RELEASE_VERSION;

/** @type {import('@sveltejs/kit').Config} */
const config = {
  preprocess: vitePreprocess(),
  compilerOptions: { runes: true },
  kit: {
    adapter: adapter({ fallback: 'index.html' }),
    ...(buildVersion ? { version: { name: buildVersion } } : {}),
  },
};

export default config;
