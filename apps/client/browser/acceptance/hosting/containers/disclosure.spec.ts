import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';

test.use({ signedIn: true });

test('HSE-008: the Compose project keeps keyboard focus through expansion and collapse', async ({ page }) => {
  await page.goto('/devices/' + DEVICE_IDS.nas + '?tab=containers');
  const project = page.getByRole('button', { name: 'tracks', exact: true });
  const worker = page.getByRole('link', { name: 'tracks-worker-1', exact: true });
  await expect(project).toHaveAttribute('aria-expanded', 'false');
  const tab = test.info().project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
  await project.press(tab);
  await expect(project).not.toBeFocused();
  await page.keyboard.press('Shift+' + tab);
  await expect(project).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(project).toHaveAttribute('aria-expanded', 'true');
  await expect(worker).toBeVisible();
  await expect(project).toBeFocused();
  await expect(project).toHaveCSS('outline-style', 'solid');
  await page.screenshot({ path: test.info().outputPath('keyboard.png'), scale: 'css', animations: 'disabled' });
  await page.keyboard.press('Space');
  await expect(project).toHaveAttribute('aria-expanded', 'false');
  await expect(worker).toHaveCount(0);
  await expect(project).toBeFocused();
});

test.describe('phone with reduced motion', () => {
  test.use({ hasTouch: true, viewport: { width: 320, height: 844 }, reducedMotion: 'reduce' });

  test('HSE-008: a tap on either edge of the project toggles its containers', async ({ page }) => {
    await page.addInitScript(() => localStorage.setItem('anima.theme', 'light'));
    await page.goto('/devices/' + DEVICE_IDS.nas + '?tab=containers');
    const project = page.getByRole('button', { name: 'tracks', exact: true });
    const worker = page.getByRole('link', { name: 'tracks-worker-1', exact: true });
    await expect(project).toHaveAttribute('aria-expanded', 'false');
    await page.evaluate(async () => { await document.fonts.ready; });
    for (const open of [true, false]) {
      const box = await project.evaluate(node => {
        node.scrollIntoView({ block: 'center' });
        const { x, y, width, height } = node.getBoundingClientRect();
        return { x, y, width, height };
      });
      expect(box.width).toBeGreaterThanOrEqual(44);
      expect(box.height).toBeGreaterThanOrEqual(44);
      await page.touchscreen.tap(box.x + box.width / 2, box.y + (open ? 2 : box.height - 2));
      await expect(project).toHaveAttribute('aria-expanded', String(open));
      if (open) await expect(worker).toBeVisible();
      else await expect(worker).toHaveCount(0);
      await page.screenshot({ path: test.info().outputPath(open ? 'expanded.png' : 'collapsed.png'), scale: 'css', animations: 'disabled' });
      if (open) {
        const row = page.getByRole('row', { name: /tracks-worker-1/ });
        await row.evaluate(node => node.scrollIntoView({ block: 'end' }));
        await expect(worker).toBeInViewport({ ratio: 1 });
        expect(await worker.evaluate(node => {
          const { left, right, top, bottom } = node.getBoundingClientRect();
          return node.contains(document.elementFromPoint((left + right) / 2, (top + bottom) / 2));
        })).toBe(true);
        await page.screenshot({ path: test.info().outputPath('worker.png'), scale: 'css', animations: 'disabled' });
      }
    }
  });
});
