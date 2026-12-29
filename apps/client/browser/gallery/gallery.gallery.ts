import { breakpoint } from '../../src/lib/motion/tokens';
import { mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { test, type BrowserContext, type Page } from '@playwright/test';
import { installSyntheticHub } from '../synthetic/synthetic-hub';
import { SCREENS } from './screens';
import { HEIGHT, MODES, PHONE_MODES, palette, storedSettings, type Mode, type Screen } from './shots';

const root = fileURLToPath(new URL('../../gallery-shots/', import.meta.url));
const SHOTS_FOLDER = palette === 'graphite' ? root : `${root}${palette}/`;
const SETTLE_MS = 400;

const numbered = SCREENS.map((screen, index) => ({ screen, file: `${String(index + 1).padStart(2, '0')}-${screen.name}.png` }));

async function prepare(context: BrowserContext, chosen: Mode, screen: Screen): Promise<void> {
  const stored = storedSettings(chosen);
  await context.addInitScript((settings) => {
    for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
  }, stored);
  const hub = await installSyntheticHub(context, screen.fixtures === undefined ? {} : { fixtures: screen.fixtures });
  if (screen.signedOut !== true) await hub.signIn();
}

/** Fonts loaded and requests quiet, so two runs of one screen give the same picture. */
async function settle(page: Page, screen: Screen): Promise<void> {
  if (screen.loading !== true) await page.waitForLoadState('networkidle');
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(SETTLE_MS);
}

async function shoot(page: Page, screen: Screen, path: string): Promise<void> {
  if (screen.target !== undefined) await screen.target(page).screenshot({ path });
  else await page.screenshot({ path, fullPage: screen.windowOnly !== true });
}

function capturePass(chosen: Mode, phone: boolean): void {
  test.describe(chosen.folder, () => {
    test.use({ viewport: { width: chosen.width, height: phone ? 844 : HEIGHT }, hasTouch: phone, colorScheme: chosen.theme });
    mkdirSync(`${SHOTS_FOLDER}${chosen.folder}`, { recursive: true });
    for (const { screen, file } of numbered) {
      if (phone !== (screen.layout === 'phone')) continue;
      if (screen.layout === 'desktop' && chosen.width < breakpoint.compact.maxPx) continue;
      test(file, async ({ page, context }) => {
        await prepare(context, chosen, screen);
        await screen.open(page);
        await settle(page, screen);
        await shoot(page, screen, `${SHOTS_FOLDER}${chosen.folder}/${file}`);
      });
    }
  });
}

for (const chosen of MODES) capturePass(chosen, false);
for (const chosen of PHONE_MODES) capturePass(chosen, true);
