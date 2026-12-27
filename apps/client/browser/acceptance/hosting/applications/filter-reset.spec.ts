import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1440, height: 900 } });

for (const width of [800, 1440]) {
  test('HSE-021: clear a filter without reopening hidden application details at ' + String(width) + 'px', async ({ page, watch }, info) => {
    await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 800 ? 'dark' : 'light');
    await page.goto('/hosting');
    const toolbar = page.getByRole('toolbar', { name: /^Find/ });
    const machine = toolbar.getByRole('combobox', { name: 'Machine' });
    const sort = toolbar.getByRole('combobox', { name: 'Sort' });
    const search = toolbar.getByRole('searchbox');
    const app = page.getByRole('button', { name: 'ollama on gpu-box', exact: true });
    const inspector = page.getByRole('button', { name: 'Close inspector' });
    await machine.selectOption({ label: 'gpu-box' });
    await sort.selectOption('state');
    await app.press('Enter');
    await expect(inspector).toBeVisible();
    await expect(app).toHaveAttribute('aria-expanded', 'true');
    await search.fill('missing-app');
    await expect(inspector).toHaveCount(0);
    await expect(app).toHaveCount(0);
    await expect(page.getByText('No matching applications.', { exact: true })).toBeVisible();
    await page.setViewportSize({ width, height: 900 });
    const clear = page.getByRole('button', { name: 'Clear filters' });
    await clear.focus();
    await expect(clear).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: info.outputPath('empty.png'), scale: 'css', animations: 'disabled' });
    const route = page.getByRole('columnheader', { name: 'Route', exact: true });
    expect(await route.evaluate(node => {
      const label = document.createRange();
      label.selectNodeContents(node);
      return label.getClientRects().length;
    })).toBe(1);
    await page.keyboard.press('Enter');
    await expect(clear).toHaveCount(0);
    await page.screenshot({ path: info.outputPath('reset.png'), scale: 'css', animations: 'disabled' });
    await expect(page.getByRole('dialog', { name: 'ollama' })).toHaveCount(0);
    await expect(inspector).toHaveCount(0);
    await expect(app).toHaveAttribute('aria-expanded', 'false');
    await expect(search).toBeFocused();
    await expect(search).toHaveValue('');
    await expect(machine).toHaveValue('');
    await expect(sort).toHaveValue('state');
    await app.press('Enter');
    const close = width === 800 ? page.getByRole('dialog', { name: 'ollama' }).getByRole('button', { name: 'Close', exact: true }) : inspector;
    await expect(close).toBeVisible();
    await close.press('Enter');
    await expect(app).toBeFocused();
    expect(watch.pageErrors).toEqual([]);
  });
}
