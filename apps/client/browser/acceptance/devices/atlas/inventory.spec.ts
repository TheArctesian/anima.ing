import { getOperationAST, parse } from 'graphql';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1280, height: 800 } });

test('D18-ATLAS: the map waits for inventory, then survives a failed filter refresh', async ({ page, watch }, info) => {
  let release = (): void => undefined;
  const held = new Promise<void>((resolve) => { release = resolve; });
  let reject = true;
  await page.route('**/graphql', async route => {
    const body = route.request().postDataJSON() as { query: string };
    if (getOperationAST(parse(body.query))?.name?.value !== 'Devices') return route.fallback();
    await held;
    if (!reject) return route.fallback();
    await route.fulfill({ json: { data: null, errors: [
      { message: 'Devices unavailable.', extensions: { code: 'INTERNAL' } },
    ] } });
  });
  const map = page.getByRole('group', { name: '3D device map' });
  const edit = page.getByRole('button', { name: 'Set location' });
  const retry = page.getByRole('button', { name: 'Try again', exact: true });
  const workspace = page.locator('.devices-workspace');
  const search = page.getByRole('searchbox', { name: 'Search by name' });
  const checkWaiting = async () => {
    await expect(page.getByText('0 of 0 mapped')).toHaveCount(0);
    await expect(page.getByText('Set a location to place a device on the map.')).toHaveCount(0);
    await expect(edit).toHaveCount(0);
    await expect(map).toHaveCount(0);
  };
  let size;
  try {
    await page.goto('/devices', { waitUntil: 'domcontentloaded' });
    await expect(page.getByRole('status').filter({ hasText: 'Loading the devices' })).toBeAttached();
    await expect(search).toBeVisible();
    await page.evaluate(() => document.fonts.ready);
    size = await workspace.boundingBox();
    await page.screenshot({ path: info.outputPath('waiting.png') });
    await checkWaiting();
  } finally {
    release();
  }
  await expect(page.getByText(/Devices did not load/)).toBeVisible();
  await checkWaiting();
  await page.screenshot({ path: info.outputPath('failed.png') });
  reject = false;
  await retry.press('Enter');
  await expect(page.getByRole('link', { name: 'mac-studio', exact: true })).toBeVisible();
  await expect(map).toBeVisible();
  await expect(edit).toBeVisible();
  await expect(page.getByText(/^\d+ of 8 mapped$/)).toBeVisible();
  expect(await workspace.boundingBox()).toEqual(size);
  const surface = await map.elementHandle();
  reject = true;
  await search.fill('mac-studio');
  await expect(retry).toBeVisible();
  await expect(page.getByText(/^\d+ of 8 mapped$/)).toBeVisible();
  expect(await map.evaluate((node, previous) => node === previous, surface)).toBe(true);
  reject = false;
  await retry.click();
  await expect(page.getByText(/^\d+ of 1 mapped$/)).toBeVisible();
  await expect(retry).toHaveCount(0);
  await page.screenshot({ path: info.outputPath('recovered.png') });
  expect(watch.pageErrors).toEqual([]);
});
