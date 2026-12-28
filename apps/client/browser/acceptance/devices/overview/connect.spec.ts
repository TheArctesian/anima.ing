import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';
import { checkPhoneIcon, openOverview, phones, prepare } from './phone';

test.use({ signedIn: true, reducedMotion: 'reduce', hasTouch: true });

test('MOB-015: retain the desktop SSH drawing on the phone', async ({ page, hub, watch }) => {
  await checkPhoneIcon(page, DEVICE_IDS.gpuBox, 'SSH to gpu-box');
  expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(0);
  expect(watch.pageErrors).toEqual([]);
});

for (const width of phones) {
  test('MOB-015: Overview connection controls fit at ' + String(width) + 'px', async ({ page, hub, watch }) => {
    await prepare(page, width);
    await openOverview(page, width);
    const head = page.locator('.phone-device-head');
    const menu = head.getByRole('button', { name: 'More ways to connect to gpu-box' });
    await expect(menu).toBeVisible();
    await page.screenshot({ path: test.info().outputPath('header.png'), scale: 'css', animations: 'disabled' });
    for (const button of [menu, head.getByRole('button', { name: 'Settings of gpu-box' }), head.locator('.main')]) {
      await expect(button).toBeInViewport({ ratio: 0.99, timeout: 2000 });
      const box = await button.boundingBox();
      expect(box?.width).toBeGreaterThanOrEqual(44);
      expect(box?.height).toBeGreaterThanOrEqual(44);
    }
    const main = head.getByRole('button', { name: 'SSH to gpu-box', exact: true });
    await expect(main).toHaveText('');
    await expect(main.locator('svg')).toHaveCount(1);
    await menu.tap();
    const list = page.getByRole('menu', { name: 'More ways to connect to gpu-box' });
    await expect(list).toBeInViewport({ ratio: 0.99 });
    await expect(list.getByRole('menuitem').first()).toBeFocused();
    await page.screenshot({ path: test.info().outputPath('menu.png'), scale: 'css', animations: 'disabled' });
    await page.keyboard.press('Escape');
    await expect(menu).toBeFocused();
    expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(0);
    await main.tap();
    await expect.poll(() => hub.recording.where({ operation: 'StartSession' }).length).toBe(1);
    expect(watch.pageErrors).toEqual([]);
  });
}

for (const width of phones) {
  test('MOB-015: current device tab clears the scroll arrows at ' + String(width) + 'px', async ({ page, watch }) => {
    await prepare(page, width);
    await openOverview(page, width);
    const tabs = page.locator('.phone-device-tabs');
    const active = tabs.getByRole('tab', { selected: true });
    async function readable(name: string): Promise<void> {
      await expect(active).toHaveAccessibleName(name);
      await expect.poll(() => active.evaluate(node => {
        const word = node.querySelector('.word')?.getBoundingClientRect();
        if (!word) return false;
        const y = word.top + word.height / 2;
        return [word.left + 1, word.right - 1].every(x => node.contains(document.elementFromPoint(x, y)));
      }), { timeout: 2500 }).toBe(true);
    }
    await readable('Overview');
    await active.press('ArrowRight');
    const checks = tabs.getByRole('tab', { name: 'Checks' });
    await expect(checks).toBeFocused();
    await checks.press('Enter');
    await readable('Checks');
    const more = tabs.locator('summary');
    await more.tap();
    const containers = tabs.getByRole('button', { name: 'Containers' });
    await expect(containers).toBeInViewport({ ratio: 0.99 });
    await containers.tap();
    await readable('Containers');
    await expect(more).toBeFocused();
    expect(watch.pageErrors).toEqual([]);
  });
}

for (const width of [600, 1280]) {
  test('DS-04: the open connection menu follows a narrower viewport from ' + String(width) + 'px', async ({ page, hub, watch }) => {
    await prepare(page, width);
    await openOverview(page, width);
    const name = 'More ways to connect to gpu-box';
    const toggle = page.getByRole('button', { name, exact: true });
    const menu = page.getByRole('menu', { name, exact: true });
    await toggle.press('ArrowUp');
    await expect(menu.getByRole('menuitem').last()).toBeFocused();
    expect(await toggle.getAttribute('aria-controls')).toBe(await menu.getAttribute('id'));
    await page.setViewportSize({ width: width === 600 ? 320 : 810, height: 640 });
    await expect(menu).toBeInViewport({ ratio: 0.99, timeout: 2500 });
    await page.keyboard.press('Home');
    await expect(menu.getByRole('menuitem').first()).toBeFocused();
    await page.screenshot({ path: test.info().outputPath('resized.png'), animations: 'disabled', scale: 'css' });
    await page.keyboard.press('Escape');
    await expect(toggle).toBeFocused();
    await expect(menu).toHaveCount(0);
    await expect(toggle).not.toHaveAttribute('aria-controls');
    expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(0);
    expect(watch.pageErrors).toEqual([]);
  });
}

test('UI-013: phone tab arrows scroll from the edges of their touch targets', async ({ page, watch }) => {
  await prepare(page, 320);
  await openOverview(page, 320);
  const strip = page.locator('.phone-device-tabs');
  const list = strip.getByRole('tablist');
  const left = () => list.evaluate(node => node.scrollLeft);
  for (const [title, x] of [['More tabs', 5], ['Earlier tabs', 39]] as const) {
    const arrow = strip.getByTitle(title);
    await expect(arrow).toBeInViewport({ ratio: 0.99 });
    const rect = await arrow.boundingBox();
    if (!rect) throw new Error('Missing scroll arrow: ' + title);
    expect(rect.width).toBeGreaterThanOrEqual(44);
    expect(rect.height).toBeGreaterThanOrEqual(44);
    const before = await left();
    // Check the text behind the transparent margin too. At 200% the first
    // letter of Checks used to show through the right arrow beside Overview.
    const more = strip.locator('summary');
    const menu = await more.boundingBox();
    if (!menu) throw new Error('Missing More menu');
    expect(rect.x + rect.width).toBeLessThanOrEqual(menu.x);
    for (const control of [arrow, more]) {
      const covered = await control.evaluate(node => {
        const { left, right, top, height } = node.getBoundingClientRect();
        for (let x = left + 1; x < right; x += 1) {
          const word = document.elementsFromPoint(x, top + height / 2).find(el => el.matches('[role=tab] .word'));
          if (word) return word.textContent;
        }
        return null;
      });
      expect(covered, title).toBeNull();
    }
    // Tap inside the added padding, outside the visible 24px arrow.
    await page.touchscreen.tap(rect.x + x, rect.y + 22);
    if (title === 'More tabs') await expect.poll(left).toBeGreaterThan(before);
    else await expect.poll(left).toBeLessThan(before);
    await expect(strip.getByRole('tab', { selected: true })).toHaveAccessibleName('Overview');
    await expect(strip.locator('details')).not.toHaveAttribute('open');
  }
  await expect.poll(left).toBe(0);
  await page.screenshot({ path: test.info().outputPath('arrows.png'), animations: 'disabled', scale: 'css' });
  expect(watch.pageErrors).toEqual([]);
});
