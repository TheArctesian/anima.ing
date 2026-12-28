import { expect, test } from '../../test-hub';
import { HUB_ORIGIN } from '../../synthetic/access';
import { openDevices } from '../screens';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1280, height: 800 } });

test('RA-032: keep the SSH session reachable when the Files ticket fails', async ({ page, watch, hub }, info) => {
  let requests = 0;
  await page.addInitScript(() => localStorage.setItem('anima.theme', 'light'));
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query } = route.request().postDataJSON() as { query: string };
    if (!query.includes('mutation OpenFiles')) return route.fallback();
    requests++;
    await route.fulfill({ json: { errors: [{ message: 'Files unavailable' }] } });
  });
  await openDevices(page);
  await page.getByRole('button', { name: 'SSH to gpu-box' }).click();
  const tab = page.getByRole('tab', { name: /gpu-box/ });
  const terminal = page.getByRole('group', { name: 'Terminal of gpu-box' });
  const files = page.getByRole('button', { name: 'Files', exact: true });
  await expect(files).toBeEnabled();
  await files.click();
  const panel = page.getByRole('region', { name: 'Files on the device' });
  await expect(panel.getByRole('status')).toHaveText('Could not open the file connection. Check the session is still running.');
  await expect(panel.getByRole('button', { name: 'Upload file' })).toHaveAttribute('aria-disabled', 'true');
  await expect(panel).toBeInViewport({ ratio: 0.99 });
  await expect(tab).toHaveAttribute('aria-selected', 'true');
  await expect(tab.locator('..').locator('.close')).toBeInViewport({ ratio: 0.99 });
  await expect(terminal).toBeVisible();
  const right = await terminal.evaluate(node => node.getBoundingClientRect().right);
  expect(await panel.evaluate(node => node.getBoundingClientRect().left)).toBeGreaterThanOrEqual(right);
  await page.screenshot({ path: info.outputPath('files.png'), scale: 'css' });
  await files.click();
  await expect(panel).toBeHidden();
  await expect(terminal).toBeVisible();
  expect(requests).toBe(1);
  expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(1);
  expect(watch.pageErrors).toEqual([]);
});
