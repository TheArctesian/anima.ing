import type { Page } from '@playwright/test';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { expect, test } from '../../../../test-hub';

function controls(page: Page) {
  return {
    find: page.getByRole('button', { name: 'Find a conversation', exact: true }),
    search: page.getByRole('searchbox', { name: 'Search conversations', exact: true }),
  };
}

async function capture(page: Page, name: string) {
  await expectPhoneFrame(page);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function openSearch(page: Page) {
  const { find, search } = controls(page);
  await expect(find).toHaveAttribute('aria-pressed', 'false');
  await expect(find).toBeInViewport({ ratio: 1 });
  expect(await find.evaluate(node => Math.min(node.clientHeight, node.clientWidth))).toBeGreaterThanOrEqual(44);
  await find.tap();
  await expect(search).toBeFocused();
  await expect(search).toHaveValue('');
  await expect(search).toBeInViewport({ ratio: 1 });
  await expect(find).toHaveAttribute('aria-pressed', 'true');
}

async function expectClosed(page: Page, via: 'tap' | 'escape') {
  const { find, search } = controls(page);
  await expect(search).toHaveCount(0);
  await expect(find).toHaveAttribute('aria-pressed', 'false');
  await expect(find).toBeFocused();
  await expect(find).toBeInViewport({ ratio: 1 });
  if (via === 'tap') {
    await expect(find).not.toHaveAttribute('data-keyboard-return');
    return;
  }
  await expect(find).toHaveCSS('outline-style', 'solid');
  expect(await find.evaluate(node => {
    const style = getComputedStyle(node);
    const ring = parseFloat(style.outlineWidth) + parseFloat(style.outlineOffset);
    const rect = node.getBoundingClientRect();
    const swatch = document.createElement('span');
    swatch.style.color = 'var(--focus-ring)';
    node.append(swatch);
    const focus = getComputedStyle(swatch).color;
    swatch.style.color = 'transparent';
    const clear = getComputedStyle(swatch).color;
    swatch.remove();
    return ring > 0 && style.outlineColor === focus && focus !== clear &&
      rect.left >= ring && rect.right + ring <= innerWidth && rect.top >= ring && rect.bottom + ring <= innerHeight;
  })).toBe(true);
}

for (const [width, userAgent, theme] of [[320, ANDROID, 'dark'], [390, IPHONE, 'light']] as const) {
  test.describe('Phone inbox search at ' + String(width) + 'px', () => {
    test.use({ signedIn: true, hasTouch: true, viewport: { width, height: 680 }, userAgent, colorScheme: theme });

    test.beforeEach(async ({ page, context }) => {
      await installDesktopShell(context, EVERY_STATE);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    });

    test('DS-14: type immediately in the empty inbox and return focus on dismissal', async ({ page, watch }) => {
      await page.goto('/code');
      const empty = page.getByRole('heading', { name: 'No threads yet' });
      await expect(empty).toBeVisible();
      await capture(page, 'inbox');
      const { find, search } = controls(page);
      await openSearch(page);
      await page.keyboard.type('checkout');
      await expect(search).toHaveValue('checkout');
      await capture(page, 'find');
      await find.tap();
      await expectClosed(page, 'tap');
      await page.keyboard.press('Enter');
      await expect(search).toBeFocused();
      await expect(search).toHaveValue('');
      await page.keyboard.press('Escape');
      await expectClosed(page, 'escape');
      await expect(empty).toBeVisible();
      await capture(page, 'dismissed');
      await openSearch(page);
      await expect(find).not.toHaveAttribute('data-keyboard-return');
      await find.tap();
      await expectClosed(page, 'tap');
      expect(watch.pageErrors).toEqual([]);
    });

    test('DS-10: filter History and dismiss search without closing the conversation drawer', async ({ context, page, watch }) => {
      await installCodeAnswers(context);
      await page.goto('/code?thread=attention');
      await page.getByRole('button', { name: 'History', exact: true }).tap();
      const history = page.getByRole('dialog', { name: 'History' });
      const row = history.getByRole('link', { name: /Review checkout changes/ });
      await expect(row).toBeVisible();
      await openSearch(page);
      await page.keyboard.type('storefront');
      const results = history.getByRole('list', { name: 'Threads found' });
      await expect(results.getByRole('link')).toHaveCount(1);
      await expect(row).toBeInViewport({ ratio: 1 });
      await capture(page, 'filtered');
      await page.keyboard.type('z');
      await expect(history.getByText('No matching conversations.')).toBeVisible();
      await expect(row).toHaveCount(0);
      await page.keyboard.press('Escape');
      await expectClosed(page, 'escape');
      await expect(history).toBeVisible();
      await expect(row).toBeVisible();
      await capture(page, 'history-restored');
      await page.keyboard.press('Escape');
      await expect(history).toBeHidden();
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
