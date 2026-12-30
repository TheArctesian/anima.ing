import type { Locator, Page, TestInfo } from '@playwright/test';
import { POOL_ANSWER, withHub } from '../../../../src/lib/hosted/usage/usage.fixture';
import { BEARER_TOKEN, HUB_ORIGIN } from '../../../synthetic/access';
import { expect, test } from '../../../test-hub';

const ANDROID = 'Mozilla/5.0 (Linux; Android 15; Pixel 8; wv) AppleWebKit/537.36 Mobile Safari/537.36';
const IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148';
const expired = { brand: 'amex', last4: '0042', exp_month: 3, exp_year: 2020 };
const replacement = { brand: 'visa', last4: '4242', exp_month: 9, exp_year: 2099 };
const billing = '/settings#settings-billing';

// Only the account site gives the shell a card. The browser door never does (account-usage §2.2).
async function shell(page: Page, theme: string, usage: object) {
  await page.addInitScript(({ origin, token, theme, usage, expired, replacement }) => {
    localStorage.setItem('anima.hubAddress', origin);
    localStorage.setItem('anima.hostedHub', origin);
    localStorage.setItem('anima.theme', theme);
    Reflect.set(window, 'isTauri', true);
    Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined });
    Reflect.set(window, '__TAURI_INTERNALS__', {
      metadata: { currentWindow: { label: 'main' }, currentWebview: { windowLabel: 'main' } },
      transformCallback: () => 1,
      unregisterCallback: () => undefined,
      invoke: async (name: string) => {
        if (name === 'access_token_read') return token;
        if (name === 'link_status') return { joined: false };
        if (name === 'cloud_apple_solo') return { state: 'offer', price: '¤1.00', period: 'month' };
        if (name !== 'cloud_hub_usage') return null;
        sessionStorage.setItem('reads', String(Number(sessionStorage.getItem('reads')) + 1));
        const next = sessionStorage.getItem('next-card');
        return next === null ? usage : { ...usage, card: next === 'expired' ? expired : replacement };
      },
    });
  }, { origin: HUB_ORIGIN, token: BEARER_TOKEN, theme, usage, expired, replacement });
  await page.goto(billing);
  await expect(page.getByText('Hobby', { exact: true })).toBeVisible();
}

async function frame(target: Locator, info: TestInfo, name: string) {
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect.poll(() => target.evaluate(node => {
    const box = node.getBoundingClientRect();
    return node.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2));
  })).toBe(true);
  await target.page().screenshot({ path: info.outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function visit(link: Locator, keyboard: boolean) {
  await expect(link).toHaveAttribute('href', 'https://cloud.anima.ing/account/billing');
  await expect(link).toHaveAttribute('target', '_blank');
  await expect(link).toHaveAttribute('rel', 'noopener noreferrer');
  // Run the real click handler but never open a payment page.
  await link.evaluate(node => node.addEventListener('click', event => event.preventDefault(), { once: true }));
  if (keyboard) await link.page().keyboard.press('Enter');
  else await link.tap();
}

async function back(page: Page, card: 'expired' | 'replacement') {
  await page.evaluate(card => {
    sessionStorage.setItem('next-card', card);
    window.dispatchEvent(new Event('focus'));
  }, card);
}

for (const [width, theme] of [[320, 'dark'], [390, 'light']] as const) {
  test.describe(`HM-T71 Android billing at ${width}px ${theme}`, () => {
    test.use({ userAgent: ANDROID, hasTouch: true, viewport: { width, height: 740 } });
    test('Refresh a missing card on return and replace an expired card after a delayed update', async ({ page, watch }, info) => {
      await shell(page, theme, { ...POOL_ANSWER, card: null });
      const account = page.getByRole('link', { name: 'Open account' });
      const add = page.getByRole('link', { name: 'Add a card' });
      const change = page.getByRole('link', { name: 'Change card' });
      const reads = () => page.evaluate(() => Number(sessionStorage.getItem('reads')));
      await expect(page.getByText('No card', { exact: true })).toBeVisible();
      await frame(add, info, 'missing');
      await visit(add, false);
      await back(page, 'expired');
      await expect(page.getByText('American Express ending 0042')).toBeVisible();
      await expect(page.getByText('Expired 03/2020')).toBeVisible();
      await expect(add).toHaveCount(0);
      await account.press(info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
      await expect(change).toBeFocused();
      await expect(change).toHaveCSS('outline-style', 'solid');
      await frame(change, info, 'expired');
      await visit(change, true);
      const before = await reads();
      await back(page, 'expired');
      await expect.poll(reads).toBe(before + 1);
      await expect(page.getByText('Expired 03/2020')).toBeVisible();
      await back(page, 'replacement');
      await expect(page.getByText('Visa ending 4242')).toBeVisible();
      await expect(page.getByText('Expires 09/2099')).toBeVisible();
      await expect(page.getByText('Expired 03/2020')).toHaveCount(0);
      await frame(change, info, 'replaced');
      await back(page, 'expired');
      expect(await reads()).toBe(before + 2);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

for (const [name, userAgent, usage, hint] of [
  ['iOS store', IPHONE, { ...POOL_ANSWER, card: expired }, 'Restore purchases'],
  ['Apple payer', ANDROID, { ...POOL_ANSWER, paid_through: 'apple', card: expired }, 'Paid through Apple.'],
  ['other payer', ANDROID, { ...withHub({ paid_by_another: true }), card: expired }, 'Another Anima.ing account pays for this hub.'],
] as const) {
  test.describe(`HM-T71 ${name} at 360px dark`, () => {
    test.use({ userAgent, hasTouch: true, viewport: { width: 360, height: 740 } });
    test('Keep the plan visible and omit the payment method', async ({ page, watch }, info) => {
      await shell(page, 'dark', usage);
      const target = page.getByText(hint, { exact: true });
      await expect(target).toBeVisible();
      await expect(page.getByText('Payment method', { exact: true })).toHaveCount(0);
      await expect(page.getByText(/ending 0042/)).toHaveCount(0);
      await expect(page.getByRole('link', { name: /Change card|Add a card/ })).toHaveCount(0);
      await expect(page.getByRole('link', { name: 'Open account' })).toHaveCount(userAgent === IPHONE ? 0 : 1);
      await frame(target, info, 'excluded');
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

test.describe('HM-T71 browser door at 1280px', () => {
  test.use({ signedIn: true, viewport: { width: 1280, height: 800 } });
  test('Unknown card leaves the browser invoice visible without an add prompt', async ({ page, watch }, info) => {
    await page.addInitScript(origin => localStorage.setItem('anima.hostedHub', origin), HUB_ORIGIN);
    await page.route('**/_door/usage', route => route.fulfill({ json: POOL_ANSWER }));
    await page.goto(billing);
    await expect(page.getByText('Hobby', { exact: true })).toBeVisible();
    await expect(page.getByText(/The invoice for November 2026 comes at the start of December 2026/)).toBeVisible();
    await expect(page.getByText('Payment method', { exact: true })).toHaveCount(0);
    await expect(page.getByRole('link', { name: /Change card|Add a card/ })).toHaveCount(0);
    await frame(page.getByRole('link', { name: 'Open account' }), info, 'door');
    expect(watch.pageErrors).toEqual([]);
  });
});
