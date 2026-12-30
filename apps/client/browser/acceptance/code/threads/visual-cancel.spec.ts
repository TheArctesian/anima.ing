import type { Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { PARENT } from '../../../gallery/code-shell/reply-workspace';
import { connectFixture, scenario, select } from '../../../gallery/code-shell/replies/reply-fixture';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1280, height: 900 } });

type Capture = (name: string) => Promise<void>;

async function cancelRegion(page: Page, capture: Capture) {
  const pair = page.getByRole('figure', { name: 'Before and after' });
  const before = pair.getByRole('button', { name: 'Enlarge before image' });
  const after = pair.getByRole('button', { name: 'Enlarge after image' });
  await before.scrollIntoViewIfNeeded();
  await before.press('ArrowRight');
  await expect(after).toBeFocused();
  await expect(after).toBeInViewport({ ratio: 1 });
  await expect(pair.getByText('The header changed.')).toBeVisible();
  // Both lazy thumbnails must have decoded before recording the comparison.
  for (const [button, alt] of [[before, 'Warm header'], [after, 'Blue header']] as const) {
    const thumbnail = button.locator('img');
    await expect(thumbnail).toHaveAttribute('alt', alt);
    const dimensions = await thumbnail.evaluate(async image => {
      if (!(image instanceof HTMLImageElement)) throw new Error('Expected an image thumbnail');
      await image.decode();
      return [image.naturalWidth, image.naturalHeight];
    });
    expect(dimensions).toEqual([128, 64]);
  }
  await capture('comparison');
  await page.keyboard.press('Enter');
  const inspector = page.getByRole('region', { name: 'Image comparison inspector' });
  await expect(inspector.getByRole('heading', { name: 'Image comparison' })).toBeFocused();
  await expect(inspector.getByRole('button', { name: 'After', exact: true })).toHaveAttribute('aria-pressed', 'true');
  await expect(inspector.getByRole('img', { name: 'Blue header' })).toBeVisible();
  const selectRegion = inspector.getByRole('button', { name: 'Select region' });
  await expect(selectRegion).toBeEnabled();
  await selectRegion.press('Enter');
  const region = inspector.getByRole('region', { name: 'Select image region' });
  const x = region.getByRole('spinbutton', { name: 'X', exact: true });
  const width = region.getByRole('spinbutton', { name: 'Width' });
  const add = region.getByRole('button', { name: 'Add region to chat' });
  await expect(add).toBeEnabled();
  await expect(width).toHaveValue('128');
  // X is valid on its own, but shifts the full-width crop outside the original image.
  await x.fill('32');
  await expect(add).toBeDisabled();
  await capture('outside-image');
  await width.fill('96');
  await expect(add).toBeEnabled();
  await expect(add).toBeInViewport({ ratio: 1 });
  await capture('corrected-region');
  await width.press('Escape');
  await expect(region).toHaveCount(0);
  await expect(selectRegion).toBeFocused();
  await expect(selectRegion).toHaveAttribute('aria-expanded', 'false');
  await page.keyboard.press('Escape');
  await expect(inspector).toHaveCount(0);
  await expect(after).toBeFocused();
}

async function cancelPoint(page: Page, capture: Capture, tab: string) {
  const open = page.getByRole('button', { name: 'Open chart', exact: true });
  const inspector = page.getByRole('region', { name: 'Chart inspector' });
  const chart = inspector.getByRole('figure', { name: 'Editor timings' });
  const point = chart.getByRole('button', { name: 'After, Search, 76 ms' });
  const add = chart.getByRole('button', { name: 'Add selected points to chat' });
  await open.press('Enter');
  await expect(inspector.getByRole('heading', { name: 'Chart' })).toBeFocused();
  await expect(add).toBeDisabled();
  await chart.getByRole('button', { name: 'Before, Search, 82 ms' }).press(tab);
  await expect(point).toBeFocused();
  await page.keyboard.press('Space');
  await expect(point).toHaveAttribute('aria-pressed', 'true');
  await expect(chart.getByText('After, Search, 76 ms', { exact: true })).toBeVisible();
  await expect(add).toBeEnabled();
  await expect(point).toBeInViewport({ ratio: 1 });
  await expect(point).toBeFocused();
  await expect(point).toHaveCSS('outline-style', 'solid');
  await expect(point).not.toHaveCSS('outline-width', '0px');
  await expect.poll(() => point.evaluate(node => {
    const box = node.getBoundingClientRect();
    const scroller = node.closest('[role="region"]')?.getBoundingClientRect();
    return scroller !== undefined && box.left >= scroller.left && box.right <= scroller.right
      && [box.left + 1, box.right - 1].every(x => [box.top + 1, box.bottom - 1].every(y =>
        node.contains(document.elementFromPoint(x, y))));
  })).toBe(true);
  await capture('selected-point');
  await page.keyboard.press('Escape');
  await expect(inspector).toHaveCount(0);
  await expect(open).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(point).toHaveAttribute('aria-pressed', 'false');
  await expect(add).toBeDisabled();
  await inspector.getByRole('button', { name: 'Close chart' }).press('Enter');
  await expect(open).toBeFocused();
}

for (const theme of ['light', 'dark'] as const) {
  test(`DS-10: cancel a corrected reply crop and a selected chart point without changing the draft in ${theme}`, async ({ page, context, watch, browserName }, info) => {
    await installDesktopShell(context, scenario());
    await context.addInitScript(() => Reflect.set(window, '__TAURI_EVENT_PLUGIN_INTERNALS__', { unregisterListener: () => undefined }));
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/code');
    await select(page, /Source comparison/);
    await connectFixture(page, PARENT);
    const editor = page.getByRole('textbox', { name: /^Message/ });
    const draft = 'Check the Search timing.';
    await editor.fill(draft);
    const capture = async (name: string) => {
      await page.screenshot({ path: info.outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
    };
    await cancelRegion(page, capture);
    await expect(editor).toHaveText(draft);
    await cancelPoint(page, capture, browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
    await expect(editor).toHaveText(draft);
    await expect(page.getByRole('list', { name: 'Draft context' })).toHaveCount(0);
    await expect(page.getByRole('button', { name: 'Preview Reply region.png' })).toHaveCount(0);
    expect(await page.evaluate(() => Reflect.get(window, '__replyAttachmentCalls') as unknown[])).toEqual([]);
    expect(watch.pageErrors).toEqual([]);
  });
}
