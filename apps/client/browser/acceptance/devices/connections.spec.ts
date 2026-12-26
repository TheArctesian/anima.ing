import type { Locator } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { DEVICE_IDS } from '../screens';

const path = '/devices/' + DEVICE_IDS.gpuBox + '?tab=settings';
test.use({ signedIn: true, reducedMotion: 'reduce' });

async function checkSwitch(row: Locator) {
  const control = row.getByRole('switch').first();
  await control.evaluate(node => node.scrollIntoView({ block: 'center' }));
  expect(await control.evaluate(node => {
    const box = node.getBoundingClientRect();
    return [-21, 21].every(offset => document.elementFromPoint(box.x + box.width / 2 + offset, box.y + box.height / 2) === node
      && document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2 + offset) === node);
  })).toBe(true);
}

for (const [width, scale] of [[320, 100], [320, 200], [800, 125], [1280, 100]] as const) {
  test.describe('DS-07: connections at ' + String(width) + 'px and ' + String(scale) + '%', () => {
    test.use({ viewport: { width, height: 800 }, hasTouch: width === 320 });
    test('expanded protocols keep their controls separate and visible', async ({ page, hub, watch }) => {
      await page.addInitScript(narrow => {
        localStorage.setItem('anima.theme', narrow ? 'dark' : 'light');
        if (narrow) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
      }, width === 320);
      await page.goto(path);
      const region = page.getByRole('region', { name: 'Connections', exact: true });
      await expect(region).toBeVisible();
      await page.evaluate(async size => {
        document.documentElement.style.fontSize = String(size) + '%';
        await document.fonts.ready;
      }, scale);
      for (const protocol of ['vnc', 'rdp']) {
        const row = region.locator('[data-connection="' + protocol + '"]');
        const toggle = row.locator('button[aria-expanded]');
        const setup = row.getByRole('button', { name: 'Set up', exact: true });
        await toggle.press('Enter');
        await expect(toggle).toHaveAttribute('aria-expanded', 'true');
        await toggle.evaluate(node => node.scrollIntoView({ block: 'center' }));
        await page.screenshot({ path: test.info().outputPath(protocol + '.png'), animations: 'disabled', scale: 'css' });
        const geometry = await row.evaluate(node => {
          const button = node.querySelector('button[aria-expanded]');
          const name = button?.querySelector('.name');
          if (!button || !name) throw new Error('Missing disclosure');
          return {
            titleFits: name.getBoundingClientRect().right <= button.getBoundingClientRect().right + 1,
            contentFits: node.scrollWidth <= node.clientWidth + 1,
            controlsFit: [...node.querySelectorAll('input, select, button')].every(item => {
              const box = item.getBoundingClientRect();
              return !box.width || (box.left >= node.getBoundingClientRect().left - 1 && box.right <= node.getBoundingClientRect().right + 1);
            }),
          };
        });
        const overflow = await region.evaluate(node => [...node.querySelectorAll('button, input, select, textarea, [data-connection]')]
          // The switch extends its transparent touch area beyond the painted track.
          .filter(el => (!el.matches('[role="switch"]') && el.scrollWidth > el.clientWidth + 1)
            || el.getBoundingClientRect().right > node.getBoundingClientRect().right + 1)
          .map(el => [el.id || el.getAttribute('data-connection') || el.getAttribute('role') || el.tagName, el.clientWidth, el.scrollWidth, el.getBoundingClientRect().right]));
        expect.soft(overflow).toEqual([]);
        expect.soft(geometry, protocol).toEqual({ titleFits: true, contentFits: true, controlsFit: true });
        if (width === 320) expect.soft(await setup.evaluate(node => node.getBoundingClientRect().height)).toBeGreaterThanOrEqual(44);
        await toggle.press('Enter');
        await expect(toggle).toHaveAttribute('aria-expanded', 'false');
        await setup.press('Enter');
        await expect(row.locator(protocol === 'vnc' ? '#device-vnc-port' : '#device-rdp-username')).toBeFocused();
        await expect(toggle).toHaveAttribute('aria-expanded', 'true');
        if (width === 320) await checkSwitch(row);
      }
      expect(hub.recording.where({ operation: 'UpdateDevice' })).toHaveLength(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}

test('DS-07: cancelling SSH key entry restores focus and clears the draft', async ({ page, hub }) => {
  await page.goto(path);
  const add = page.getByRole('button', { name: 'Add key', exact: true });
  await add.press('Enter');
  const field = page.getByRole('textbox', { name: 'Private key', exact: true });
  await expect(field).toBeFocused();
  await field.fill('synthetic draft only');
  await page.getByRole('button', { name: 'Cancel', exact: true }).press('Enter');
  await expect(add).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(field).toHaveValue('');
  expect(hub.recording.where({ operation: 'UpdateDevice' })).toHaveLength(0);
});
