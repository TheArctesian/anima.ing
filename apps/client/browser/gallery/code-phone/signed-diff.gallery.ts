import { expect, test, type Locator } from '@playwright/test';
import { fileURLToPath } from 'node:url';
import { contrastRatio } from '../../../../../design/src/contrast';
import { sampleInk } from '../../acceptance/chat/draft/source-paint';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { storedSettings } from '../shots';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE } from '../threads/scenario';
import { installCodeAnswers, THREAD } from './answers';
import { ANDROID, expectPhoneFrame, IPHONE } from './phone-frame';

const removed = '-  return price + tax;';
const added = '+  return price + tax - credit;';
const text = [
  'The total now includes the credit.', '',
  '~~~ts title="checkout.ts"', 'const credit = order.credit;', '~~~', '',
  '~~~diff title="checkout.ts"', '@@ -12 +12 @@', removed, added, '~~~',
].join('\n');
const agentThread = {
  ...THREAD, summary: { ...THREAD.summary, title: 'Checkout total' },
  entries: [
    { sequence: '1', content: { change: 'prompt', text: 'Apply the store credit.' } },
    { sequence: '2', content: { change: 'said', event: { kind: 'message', text } } },
  ], lastSequence: '2',
};

async function checkMarker(line: Locator, expected: string) {
  await expect(line).toHaveText(expected);
  const marker = line.locator('.sign');
  await expect(marker).toHaveText(expected.charAt(0));
  await expect(marker).toBeInViewport({ ratio: 1 });
  expect(await marker.evaluate(node => {
    const box = node.getBoundingClientRect();
    return document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2) === node;
  })).toBe(true);
  const [ink] = await sampleInk(marker);
  if (!ink) throw new Error('Missing diff marker');
  expect(ink.opacity).toBe(1);
  const { hex } = ink.foreground;
  const red = parseInt(hex.slice(1, 3), 16);
  const green = parseInt(hex.slice(3, 5), 16);
  const blue = parseInt(hex.slice(5, 7), 16);
  if (expected.startsWith('+')) expect(green).toBeGreaterThan(Math.max(red, blue));
  else expect(red).toBeGreaterThan(Math.max(green, blue));
  const ratio = contrastRatio(hex, ink.background.hex);
  expect(ratio).toBeGreaterThanOrEqual(4.5);
  return { marker: ink.text, hex, ratio };
}

for (const [device, userAgent, width, height] of [['iphone', IPHONE, 390, 844], ['android', ANDROID, 360, 800]] as const) {
  for (const theme of ['dark', 'light'] as const) {
    test.describe('Phone Code diff ' + device + ' ' + theme, () => {
      test.skip(process.env['GALLERY_CODE_PHONE'] !== '1', 'Phone Code gallery only.');
      test.use({ userAgent, viewport: { width, height }, hasTouch: true, colorScheme: theme, reducedMotion: 'reduce' });
      test('Show signed changes above the mobile follow-up field', async ({ page, context }, info) => {
        await context.addInitScript(settings => {
          for (const [key, value] of Object.entries(settings)) localStorage.setItem(key, value);
        }, storedSettings({ theme, width, dyslexic: false, folder: '' }));
        await installDesktopShell(context, EVERY_STATE);
        const hub = await installSyntheticHub(context);
        await installCodeAnswers(context);
        await hub.signIn();
        await page.route(HUB_ORIGIN + '/graphql', route => {
          const { query } = route.request().postDataJSON() as { query: string };
          if (!/MobileThreadSnapshot|MobileThreadSummaryRefresh/u.test(query)) return route.fallback();
          return route.fulfill({ json: { data: { agentThread } } });
        });
        await page.goto(HUB_ORIGIN + '/code?thread=attention');
        const messages = page.getByRole('list', { name: 'Recent messages' });
        await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
        await expect(page.getByRole('navigation', { name: 'Code thread' })).toBeInViewport({ ratio: 1 });
        await expect(page.getByRole('textbox', { name: 'Follow-up' })).toBeInViewport({ ratio: 1 });
        await expect(messages.locator('.syntax')).toBeVisible();
        await page.evaluate(() => document.fonts.ready);
        await expectPhoneFrame(page);
        const markers = [
          await checkMarker(messages.locator('.removed'), removed),
          await checkMarker(messages.locator('.added'), added),
        ];
        await info.attach('markers', { body: JSON.stringify(markers), contentType: 'application/json' });
        expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
        const folder = theme + '-' + (device === 'iphone' ? 'phone' : 'android') + '-' + String(width);
        const path = fileURLToPath(new URL('../../../gallery-shots/code-phone/' + folder + '/signed-diff.png', import.meta.url));
        await page.screenshot({ path, scale: 'css', animations: 'disabled' });
        await info.attach('signed-diff.png', { path, contentType: 'image/png' });
      });
    });
  }
}
