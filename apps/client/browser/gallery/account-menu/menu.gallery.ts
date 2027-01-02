import { mkdirSync } from 'node:fs';
import { test } from '@playwright/test';
import { IPHONE } from '../code-phone/phone-frame';
import { openCode } from './screens';
import { SCENES } from './scenes';

const OUT = process.env['MENU_OUT'] ?? '';
const ONLY = new RegExp(process.env['MENU_ONLY'] ?? '.');
for (const device of ['desktop', 'phone'] as const) for (const theme of ['dark', 'light'] as const) test.describe(`${device}-${theme}`, () => {
  test.skip(OUT === '', 'The pictures of the account menu are made only when asked: MENU_OUT names their folder.');
  const phone = device === 'phone';
  test.use({ viewport: phone ? { width: 390, height: 844 } : { width: 1440, height: 900 }, deviceScaleFactor: phone ? 2 : 1.5, colorScheme: theme, ...(phone ? { userAgent: IPHONE, hasTouch: true } : {}) });
  test.setTimeout(30_000);
  for (const scene of SCENES) {
    const open = scene[device];
    if (open === undefined || !ONLY.test(scene.name)) continue;
    test(scene.name, async ({ page }) => {
      mkdirSync(`${OUT}/${device}-${theme}`, { recursive: true });
      await openCode(page, { theme, ...(scene.bots ? { bots: scene.bots } : {}), accounts: scene.accounts ?? [] });
      await open(page);
      await page.mouse.move(2, phone ? 500 : 560);
      await page.waitForTimeout(350);
      await page.screenshot({ path: `${OUT}/${device}-${theme}/${scene.name}.png` });
    });
  }
});
