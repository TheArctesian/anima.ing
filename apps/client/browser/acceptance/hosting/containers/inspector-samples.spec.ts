import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { readings } from '../fixtures/readings';

async function checkEnlargedHeader(page: Page) {
  await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
  await page.evaluate(() => document.fonts.ready);
  const list = page.getByRole('radiogroup', { name: 'List', exact: true });
  const apps = list.getByRole('radio', { name: 'Applications' });
  const containers = list.getByRole('radio', { name: 'Containers' });
  const deploy = page.getByRole('button', { name: 'Deploy Compose', exact: true });
  for (const action of [apps, containers, deploy]) {
    await expect(action).toBeVisible();
    expect(await action.evaluate(node => {
      const rect = node.getBoundingClientRect();
      return rect.left >= 0 && rect.right <= innerWidth && node.scrollWidth <= node.clientWidth;
    })).toBe(true);
  }
  expect(await apps.evaluate(node => node.getBoundingClientRect().bottom)).toBeLessThanOrEqual(
    await containers.evaluate(node => node.getBoundingClientRect().top));
}

async function checkLimitsAndPort(page: Page) {
  const web = page.getByRole('rowheader', { name: /^mosaic-web/ });
  const db = page.getByRole('rowheader', { name: /^mosaic-db/ });
  await expect(web.getByRole('meter')).toHaveAttribute('aria-valuetext', '512.0 MiB of 1.0 GiB');
  await expect(db).toContainText('of 256.0 MiB');
  await expect(db.getByRole('meter')).toHaveCount(0);
  const port = web.locator('code');
  await expect(port).toHaveText('[2001:db8:ab:cd::1]:18080->8080/tcp');
  expect(await port.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
  expect(await port.evaluate(node => [...node.querySelectorAll('span')].map(part => {
    const range = document.createRange();
    range.selectNodeContents(part);
    return [part.textContent, new Set([...range.getClientRects()].map(rect => rect.top)).size];
  }))).toEqual([['18080', 1], ['->8080/tcp', 1]]);
  return port;
}

async function revealReading(page: Page, reading: Locator) {
  const navigation = page.getByRole('navigation', { name: 'Main', exact: true });
  await expect(navigation).toBeInViewport();
  // A viewport intersection alone misses text underneath the fixed navigation.
  let remaining = 8;
  await expect.poll(async () => {
    const top = await navigation.evaluate(node => node.getBoundingClientRect().top);
    const clear = await reading.evaluate((node, boundary) => {
      const text = document.createRange();
      text.selectNodeContents(node);
      const lines = [...text.getClientRects()];
      return lines.length > 0 && lines.every(line =>
        line.left >= 0 && line.right <= innerWidth && line.top >= 0 && line.bottom <= boundary
        && node.contains(document.elementFromPoint(line.left + line.width / 2, line.top + line.height / 2)));
    }, top);
    if (!clear && remaining > 0) {
      remaining -= 1;
      await page.keyboard.press('ArrowDown');
    }
    return clear;
  }, { intervals: [200] }).toBe(true);
}

async function captureReturnFocus(control: Locator, name: string) {
  await expect(control).toBeFocused();
  await expect(control).toBeInViewport({ ratio: 1 });
  await expect(control).toHaveCSS('outline-style', 'solid');
  await expect.poll(() => control.evaluate(node => {
    const style = getComputedStyle(node);
    const width = parseFloat(style.outlineWidth);
    const margin = Math.max(0, width + parseFloat(style.outlineOffset));
    const box = node.getBoundingClientRect();
    // Resolve the inherited token in the same colour format as the computed outline.
    const probe = document.createElement('span');
    probe.hidden = true;
    probe.style.color = 'var(--focus-ring)';
    probe.style.backgroundColor = 'transparent';
    node.append(probe);
    const { color, backgroundColor } = getComputedStyle(probe);
    probe.remove();
    return width > 0 && style.outlineColor === color && color !== backgroundColor &&
      box.left >= margin && box.right <= innerWidth - margin &&
      box.top >= margin && box.bottom <= innerHeight - margin &&
      [0.1, 0.9].every(y => node.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height * y)));
  })).toBe(true);
  await control.page().screenshot({ path: test.info().outputPath(name), animations: 'disabled', scale: 'css' });
}

async function scrollStep(back: Locator, key: 'Home' | 'ArrowDown' | 'Alt+Tab') {
  const start = await back.evaluate(node => node.getBoundingClientRect().top);
  const page = back.page();
  await page.keyboard.press(key);
  if (key === 'Alt+Tab') {
    await expect(page.getByRole('button', { name: 'Overview', exact: true })).toBeFocused();
    await page.keyboard.press('Alt+Shift+Tab');
  }
  // The focused control can cross the viewport while the browser is still scrolling.
  await expect.poll(() => back.evaluate(async (node, { before, upward }) => {
    const top = node.getBoundingClientRect().top;
    const y = window.scrollY;
    if (upward ? top <= before : top >= before) return false;
    for (let frame = 0; frame < 4; frame++) {
      await new Promise<void>(resolve => requestAnimationFrame(() => resolve()));
      if (window.scrollY !== y || node.getBoundingClientRect().top !== top) return false;
    }
    return true;
  }, { before: start, upward: key === 'Home' }), { intervals: [50] }).toBe(true);
  await expect(back).toBeFocused();
  const position = await back.evaluate(node => {
    const nav = document.querySelector('#main-nav');
    if (!nav) throw new Error('Missing phone navigation');
    const bar = nav.getBoundingClientRect();
    const style = getComputedStyle(node);
    const margin = Math.max(0, parseFloat(style.outlineWidth) + parseFloat(style.outlineOffset));
    const ringBottom = node.getBoundingClientRect().bottom + margin;
    return {
      bottomGap: Math.abs(innerHeight - bar.bottom),
      hit: nav.contains(document.elementFromPoint(innerWidth / 2, innerHeight - 1)),
      clearance: bar.top - ringBottom,
    };
  });
  expect(position.bottomGap).toBeLessThanOrEqual(1);
  expect(position.hit).toBe(true);
  return position.clearance;
}

async function revealBack(back: Locator) {
  // At double text size the summary above Back can fill the entire viewport after Home.
  let clearance = await scrollStep(back, 'Home');
  // On macOS WebKit, ArrowDown can leave the document at the top after Home.
  // Traverse to the Overview tab and back using the browser's full keyboard access shortcut.
  if (clearance < 0 && test.info().project.name === 'webkit' && process.platform === 'darwin') {
    clearance = await scrollStep(back, 'Alt+Tab');
  }
  for (let step = 0; step < 8 && clearance < 0; step++) {
    clearance = await scrollStep(back, 'ArrowDown');
  }
  expect(clearance).toBeGreaterThanOrEqual(0);
}

async function checkOverviewKeyboard(page: Page, summary: Locator, screenshot: string) {
  const dialog = page.getByRole('dialog');
  const full = dialog.getByRole('button', { name: 'Full details', exact: true });
  await expect(full).toBeInViewport({ ratio: 1 });
  await page.keyboard.press('Tab');
  await expect(dialog.getByRole('button', { name: 'Close', exact: true })).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(full).toBeFocused();
  await page.keyboard.press('Enter');
  const back = page.getByRole('button', { name: 'Back to list' });
  await expect(back).toBeFocused();
  await expect(dialog).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Overview', exact: true })).toHaveAttribute('aria-pressed', 'true');

  const reading = summary.getByText('No current reading', { exact: true });
  await expect(reading).toBeVisible();
  await revealReading(page, reading);
  await page.screenshot({ path: screenshot, animations: 'disabled', scale: 'css' });
  await revealBack(back);
  await captureReturnFocus(back, 'overview-back.png');
  await page.keyboard.press('Enter');
  await captureReturnFocus(full, 'inspector-return.png');
}

const modes = [
  ['wide desktop dark', 1440, 'dark'],
  ['wide desktop light', 1440, 'light'],
  ['compact desktop', 800, 'dark'],
  ['phone portrait touch', 390, 'light'],
  ['200% text', 320, 'dark'],
  ['reduced motion', 1280, 'light'],
] as const;

for (const [mode, width, theme] of modes) {
  const phone = width < 768;
  const openInspector = async (page: Page, sample: 'missing' | 'older' | 'limits', header?: string) => {
    const count = await readings(page, sample);
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/hosting');
    const usage = page.getByRole('button', { name: 'Resource use', exact: true });
    const select = page.getByRole('button', { name: 'mosaic on atlas', exact: true });
    await expect(select).toBeVisible();
    if (mode === '200% text') {
      await checkEnlargedHeader(page);
      if (header !== undefined) await page.screenshot({ path: header, scale: 'css' });
    }
    if (phone) await usage.tap();
    else await usage.press('Space');
    await expect.poll(count).toBe(1);
    if (phone) await select.tap();
    else await select.press('Enter');

    const summary = page.locator('.facts section').filter({ has: page.getByRole('heading', { name: 'Resource use' }) });
    await expect(summary).toBeVisible();
    await page.evaluate(() => document.fonts.ready);
    return { count, summary };
  };

  test.describe('HSE-024 inspector ' + mode, () => {
    test.use({
      signedIn: true, hasTouch: phone, viewport: { width, height: 844 },
      reducedMotion: mode === 'reduced motion' ? 'reduce' : 'no-preference',
    });

    if (mode === '200% text') {
      test('keyboard reveals the missing reading above phone navigation and returns to the inspector', async ({ page, watch }, info) => {
        const { count, summary } = await openInspector(page, 'missing');
        await checkOverviewKeyboard(page, summary, info.outputPath('overview-reading.png'));
        expect(count()).toBe(1);
        expect(watch.pageErrors).toEqual([]);
      });
    }

    for (const sample of ['missing', 'older', 'limits'] as const) {
      test('inspect ' + sample + ' readings', async ({ page, watch }, info) => {
        const header = sample === 'limits' ? info.outputPath('header.png') : undefined;
        const { count, summary } = await openInspector(page, sample, header);
        let focus = summary.locator('.usage');
        if (sample === 'missing') {
          await expect(summary).toContainText('No current reading');
          await expect(summary.locator('dd, time')).toHaveCount(0);
        } else if (sample === 'older') {
          await expect(summary).toContainText('Different sample times');
          await expect(summary.locator('dd')).toHaveText(['2 of 2 readings', '2 of 2 readings']);
          await expect(summary.locator('time')).toHaveCount(0);
        } else {
          await expect(summary.locator('dd')).toHaveText(['127.5 %', '1.0 GiB']);
          focus = await checkLimitsAndPort(page);
        }
        await expect(summary.getByRole('meter')).toHaveCount(0);
        await focus.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
        await expect(focus).toBeInViewport({ ratio: 1 });
        await expect.poll(() => focus.evaluate(node => node.getBoundingClientRect().bottom < innerHeight - 32)).toBe(true);
        await expect.poll(() => summary.evaluate(node => node.scrollWidth <= node.clientWidth)).toBe(true);
        expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
        await page.screenshot({ path: info.outputPath('inspector.png'), animations: 'disabled', scale: 'css' });
        expect(count()).toBe(1);
        expect(watch.pageErrors).toEqual([]);
      });
    }
  });
}
