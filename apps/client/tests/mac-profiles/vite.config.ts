import { fileURLToPath } from 'node:url';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vitest/config';

const path = (name: string) => fileURLToPath(new URL(name, import.meta.url));

export default defineConfig({
  envDir: false,
  publicDir: false,
  plugins: [svelte({ configFile: false }), {
    name: 'profiles-fixture-boundary',
    apply: 'build',
    generateBundle(_, bundle) {
      const files = Object.values(bundle).flatMap(file => file.type === 'chunk' ? file.moduleIds : []);
      const forbidden = files.find(file => /(?:@tauri-apps|src\/lib\/(?:desktop|link|hub|devices\/address)\/)/.test(file));
      if (forbidden) throw new Error('Unexpected transport dependency ' + forbidden);
      for (const expected of ['/exits/Profiles.svelte', '/exits/ExitBrowser.svelte', '/runtime/preferences.ts', '/mac-profiles/synthetic.ts']) {
        if (!files.some(file => file.endsWith(expected))) throw new Error('Fixture missing ' + expected);
      }
    },
  }],
  resolve: {
    conditions: ['browser'],
    alias: [
      { find: /^\$lib\/(?:hub\/context|desktop\/link\/(?:shell|exit)|link\/api|devices\/address\/api)$/, replacement: path('synthetic.ts') },
      { find: /^(?:\.\.\/cloud\/ManagedAvailability|\.\/(?:CloudExit|ExitGlobe|Protection))\.svelte$/, replacement: path('Omitted.svelte') },
      { find: '$lib', replacement: path('../../src/lib') },
    ],
  },
  build: {
    lib: { entry: path('entry.ts'), name: 'Profiles', formats: ['iife'], fileName: () => 'app.js', cssFileName: 'app' },
    emptyOutDir: false,
  },
  test: { environment: 'jsdom', include: ['tests/mac-profiles/profiles.test.ts'], maxWorkers: 1 },
});
