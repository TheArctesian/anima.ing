import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1440, height: 900 } });

test('HSE-021: closing details inside a container row returns focus to its opener', async ({ page, watch }, info) => {
  await page.goto('/hosting');
  await page.getByRole('radio', { name: 'Containers', exact: true }).press('Space');
  const opener = page.getByRole('button', { name: 'ollama on gpu-box', exact: true });
  await opener.press('Enter');
  await expect(opener).toHaveAttribute('aria-expanded', 'true');
  const close = page.getByRole('button', { name: 'Close details for ollama on gpu-box', exact: true });
  await close.press('Enter');
  await expect(close).toHaveCount(0);
  await expect(opener).toHaveAttribute('aria-expanded', 'false');
  await expect(opener).toBeFocused();
  await expect(opener).toBeInViewport({ ratio: 1 });
  await page.screenshot({ path: info.outputPath('return.png'), scale: 'css', animations: 'disabled' });
  await page.keyboard.press('Enter');
  await expect(close).toBeVisible();
  expect(watch.pageErrors).toEqual([]);
});
