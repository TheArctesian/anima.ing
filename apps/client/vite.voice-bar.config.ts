import { fileURLToPath } from 'node:url';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

const here = (path: string): string => fileURLToPath(new URL(path, import.meta.url));

// The bar of voice control is a page of its own, so its window never starts a session of the client. This runs after the
// client's build and adds one folder to it.
export default defineConfig({
  root: here('./src/voice-bar'),
  base: './',
  publicDir: false,
  plugins: [svelte({ configFile: false })],
  resolve: { alias: { $lib: here('./src/lib') } },
  build: { outDir: here('./build/voice-bar'), emptyOutDir: true },
});
