import { defineConfig, devices } from '@playwright/test';
import { runProxyUrl } from '../../isolation/shared-proxy';

// The scenes of the design board that no gallery draws: `BOARD_OUT=<folder> bunx playwright test --config browser/design/board/board.config.ts`.
export default defineConfig({
  globalTeardown: '../../isolation/global-teardown.ts',
  testDir: '.', testMatch: '*.scene.ts', outputDir: '../../../node_modules/.playwright-board',
  timeout: 60_000, expect: { timeout: 12_000 }, fullyParallel: true, workers: 3, reporter: 'list',
  use: { headless: true, baseURL: 'https://hub.anima.ing', reducedMotion: 'reduce' },
  projects: [{ name: 'webkit', use: { ...devices['Desktop Safari'], proxy: { server: await runProxyUrl('webkit') } } }],
});
