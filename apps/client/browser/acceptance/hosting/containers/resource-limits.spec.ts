import type { Locator } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { readings } from '../fixtures/readings';

async function checkPortSelection(port: Locator, mapping: string) {
  const selection = await port.evaluate(node => {
    const range = document.createRange();
    range.selectNodeContents(node);
    const selected = window.getSelection();
    selected?.removeAllRanges();
    selected?.addRange(range);
    const text = selected?.toString();
    selected?.removeAllRanges();
    const walker = document.createTreeWalker(node, NodeFilter.SHOW_TEXT);
    let target = walker.nextNode();
    while (target && !target.textContent?.includes('->')) target = walker.nextNode();
    if (!target) throw new Error('Missing port arrow');
    range.setStart(target, (target.textContent ?? '').indexOf('->'));
    range.setEnd(target, (target.textContent ?? '').length);
    return { text, lines: new Set([...range.getClientRects()].map(rect => rect.top)).size };
  });
  expect(selection).toEqual({ text: mapping, lines: 1 });
}

test.use({ signedIn: true, reducedMotion: 'reduce', hasTouch: true });

for (const [width, theme] of [[320, 'dark'], [390, 'light'], [1280, 'dark']] as const) {
  test(`HSE-024: inspect container limits and published ports at ${width}px`, async ({ page, watch }, info) => {
    const requests = await readings(page, 'limits');
    await page.setViewportSize({ width, height: 844 });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/hosting');
    const select = page.getByRole('button', { name: 'mosaic on atlas', exact: true });
    const usage = page.getByRole('button', { name: 'Resource use', exact: true });
    await expect(select).toBeVisible();
    expect(requests()).toBe(0);
    if (width < 768) await usage.tap();
    else await usage.press('Space');
    await expect(usage).toHaveAttribute('aria-pressed', 'true');
    await expect.poll(requests).toBe(1);
    const meter = page.getByRole('meter', { name: 'Container memory use' });
    await expect(meter).toHaveCount(0);
    if (width < 768) await select.tap();
    else await select.press('Enter');
    const web = page.getByRole('rowheader', { name: /^mosaic-web/ });
    const database = page.getByRole('rowheader', { name: /^mosaic-db/ });
    await expect(web.getByRole('meter')).toHaveAccessibleName('Container memory use');
    await expect(meter).toHaveAttribute('aria-valuenow', String(512 * 1024 ** 2));
    await expect(meter).toHaveAttribute('aria-valuemax', String(1024 ** 3));
    await expect(meter).toHaveAttribute('aria-valuetext', '512.0 MiB of 1.0 GiB');
    await expect(database.getByRole('meter')).toHaveCount(0);
    await expect(database).toContainText('512.0 MiB');
    await expect(database).toContainText('of 256.0 MiB');
    const mapping = '[2001:db8:ab:cd::1]:18080->8080/tcp';
    const port = web.getByText(mapping, { exact: true });
    await expect(port).toBeVisible();
    await expect(web).not.toContainText('9000/tcp');
    await page.evaluate(() => document.fonts.ready);
    await port.evaluate(node => node.scrollIntoView({ block: 'center' }));
    await expect(port).toBeInViewport({ ratio: 1 });
    expect(await port.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
    await page.screenshot({ path: info.outputPath('limits.png'), animations: 'disabled', scale: 'css' });
    await checkPortSelection(port, mapping);
    if (width < 768) {
      const sheet = page.getByRole('dialog', { name: 'mosaic' });
      await expect(sheet).toBeVisible();
      await page.keyboard.press('Escape');
      await expect(sheet).toBeHidden();
      await expect(select).toBeFocused();
      await usage.tap();
    } else await usage.press('Space');
    await expect(usage).toHaveAttribute('aria-pressed', 'false');
    if (width < 768) await select.tap();
    await expect(web).toBeVisible();
    await expect(meter).toHaveCount(0);
    await expect(port).toHaveCount(0);
    expect(requests()).toBe(1);
    expect(watch.pageErrors).toEqual([]);
  });
}
