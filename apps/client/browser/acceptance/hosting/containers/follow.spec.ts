import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { followFixture } from './follow.fixture';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const disposable = process.env['VITE_ANIMA_DISPOSABLE_FOLLOW'] === '1';
type Activate = (target: Locator) => Promise<void>;

async function capture(page: Page, target: Locator, name: string) {
  await target.evaluate(node => node.scrollIntoView({ block: 'center', inline: 'nearest' }));
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
  await expect(target).toBeInViewport({ ratio: 1 });
  expect(await target.evaluate(node => {
    const rect = node.getBoundingClientRect();
    const touch = window.innerWidth >= 768 || rect.height >= 44;
    return touch && node.clientWidth >= node.scrollWidth && [rect.top + 2, rect.bottom - 2].every(y =>
      node.contains(document.elementFromPoint(rect.left + rect.width / 2, y)));
  })).toBe(true);
}

async function exercise(page: Page, pane: Locator, activate: Activate, server: Awaited<ReturnType<typeof followFixture>>) {
  const follow = pane.getByRole('region', { name: 'Live container follow' });
  const start = follow.getByRole('button', { name: 'Follow live' });
  const stop = follow.getByRole('button', { name: 'Stop follow' });
  await capture(page, start, 'idle');
  await activate(start);
  await expect(follow.getByText('Following live')).toBeVisible();
  if (Number(page.viewportSize()?.width) >= 768) await expect(stop).toBeFocused();
  await expect(follow.getByText('Some earlier lines have expired.')).toBeVisible();
  await expect(follow.getByText('Line cut')).toBeVisible();
  await expect(pane.getByRole('button', { name: 'Download' })).toHaveCount(0);
  await expect(follow.getByText('Reconnecting')).toBeVisible();
  await expect(follow.getByText('Worker ready')).toBeVisible();
  await expect(follow.getByRole('listitem')).toHaveText(['Starting worker', /job-x+Line cut/u, 'Worker ready']);
  expect(server.cursors.slice(0, 3)).toEqual([null, 'first', 'first']);
  const lines = follow.getByRole('list', { name: 'Live log lines, oldest first' });
  if (Number(page.viewportSize()?.width) >= 768) {
    await stop.press('Tab');
    await expect(lines).toBeFocused();
    await lines.press('Shift+Tab');
    await expect(stop).toBeFocused();
  }
  await capture(page, lines, 'lines');
  await capture(page, stop, 'following');
  expect(await follow.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
  await activate(stop);
  await expect(follow.getByText('Stopped following.')).toBeVisible();
  if (Number(page.viewportSize()?.width) >= 768) await expect(start).toBeFocused();
  await expect(follow.getByRole('listitem')).toHaveCount(0);
  await expect(pane.getByRole('button', { name: 'Download' })).toBeVisible();
  await expect.poll(server.counts).toEqual({ starts: 1, stops: 1, status: 1 });
  await activate(start);
  await expect(follow.getByText('The follow is unavailable.')).toBeVisible();
  await expect(follow).not.toContainText('Other follow');
  await expect.poll(server.counts).toEqual({ starts: 2, stops: 2, status: 1 });
  await activate(start);
  await expect(follow.getByText('The source reset. This follow has ended.')).toBeVisible();
  await capture(page, start, 'reset');
  await expect.poll(server.counts).toEqual({ starts: 3, stops: 3, status: 1 });
}

async function fitsSnapshot(pane: Locator) {
  const overflow = await pane.evaluate(node => {
    const { left, right } = node.getBoundingClientRect();
    return Array.from(node.querySelectorAll('button, input, [role="radiogroup"], ol')).filter(child => {
      const box = child.getBoundingClientRect();
      return box.left < left - 1 || box.right > right + 1 || child.scrollWidth > child.clientWidth + 1;
    }).map(child => child.getAttribute('aria-label') ?? child.className);
  });
  expect(overflow).toEqual([]);
  expect(await pane.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
  const lines = pane.getByRole('radiogroup', { name: 'Lines' });
  await expect(lines.getByRole('radio')).toHaveCount(4);
  expect(await lines.evaluate(node => Array.from(node.querySelectorAll('button')).every(button => {
    const range = document.createRange();
    range.selectNodeContents(button);
    return range.getClientRects().length === 1;
  }))).toBe(true);
  expect(await pane.getByRole('searchbox').evaluate(input => {
    const style = getComputedStyle(input);
    const text = getComputedStyle(input, '::placeholder');
    const canvas = document.createElement('canvas').getContext('2d');
    if (!canvas) return false;
    canvas.font = text.fontSize + ' ' + text.fontFamily;
    const space = input.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
    return canvas.measureText(input.getAttribute('placeholder') ?? '').width <= space;
  })).toBe(true);
}

for (const [width, theme] of [[320, 'dark'], [390, 'light'], [800, 'light'], [1280, 'dark'], [1280, 'light']] as const) {
  const phone = width < 768;
  const activate = (target: Locator) => phone ? target.tap() : target.press('Enter');
  test.describe('H92 at ' + String(width) + 'px ' + theme, () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });
    test(disposable ? 'recover a live cursor, stop, reject a foreign page and report a source reset' : 'keep live follow out of the release snapshot', async ({ page, watch }) => {
      const server = await followFixture(page);
      await page.addInitScript(settings => {
        localStorage.setItem('anima.theme', settings.theme);
        if (settings.width === 320) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
      }, { width, theme });
      await page.goto('/hosting');
      await activate(page.getByRole('button', { name: 'ollama on gpu-box', exact: true }));
      await activate(page.getByRole('button', { name: 'Log of ollama', exact: true }));
      const pane = page.getByRole('region', { name: 'Log of ollama' });
      await expect(pane.getByRole('listitem')).toHaveCount(12);
      await page.evaluate(async large => {
        if (large) document.documentElement.style.fontSize = '200%';
        await document.fonts.ready;
      }, width === 320);
      if (disposable) await exercise(page, pane, activate, server);
      else {
        await expect(pane.getByRole('region', { name: 'Live container follow' })).toHaveCount(0);
        await activate(pane.getByRole('radio', { name: 'Warning' }));
        await expect(pane.getByRole('listitem')).toHaveCount(3);
        await capture(page, pane.getByRole('button', { name: 'Refresh' }), 'snapshot');
        expect(server.counts()).toEqual({ starts: 0, stops: 0, status: 0 });
      }
      await fitsSnapshot(pane);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
