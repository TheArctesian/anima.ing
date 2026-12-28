import { expect, test } from '../../test-hub';
import { DEVICE_IDS } from '../screens';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce', viewport: { width: 390, height: 844 } });
const machine = '/hosting/machines/' + DEVICE_IDS.gpuBox;

test('HSE-018: machine lookup retry opens the correct machine and explains unavailable storage', async ({ page, watch }) => {
  let failed = true;
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const wire = route.request().postDataJSON() as { query: string; variables: { diagnose?: boolean } };
    if (!failed || !wire.query.includes('query HostingMachines') || !wire.variables.diagnose) return route.fallback();
    return route.fulfill({ json: { errors: [{ message: 'Machine lookup failed.', extensions: { code: 'CONFLICT' } }] } });
  });
  await page.goto(machine);
  const retry = page.getByRole('alert').getByRole('button', { name: 'Try again' });
  await expect(retry).toBeVisible();
  failed = false;
  await retry.press('Enter');
  const title = page.getByRole('heading', { name: 'gpu-box', exact: true });
  await expect(title).toBeVisible();
  await expect(page.getByRole('link', { name: 'Device page', exact: true })).toHaveAttribute('href', '/devices/' + DEVICE_IDS.gpuBox);
  const section = page.getByRole('region', { name: 'Volumes', exact: true });
  await expect(section).toContainText('Anima holds no SSH credential for this device.');
  await page.screenshot({ path: test.info().outputPath('machine.png'), scale: 'css' });
  await expect(title).toBeFocused();
  expect(watch.pageErrors).toEqual([]);
});

test.describe('Synthetic machine with Docker access', () => {
  test.use({
    hub: async ({ context }, use) => {
      const hub = await installSyntheticHub(context, {
        fixtures: loaded => ({
          ...loaded,
          devices: loaded.devices.map(row => row.id === DEVICE_IDS.gpuBox
            ? { ...row, ssh: { ...(row.ssh as Record<string, unknown>), credentialStored: true } }
            : row),
        }),
      });
      await hub.signIn();
      await use(hub);
    },
  });

  test('HSE-018: open attached volume from machine and return to its identity', async ({ page, watch }) => {
    await page.goto(machine);
    const section = page.getByRole('region', { name: 'Volumes', exact: true });
    const link = section.getByRole('link', { name: 'ollama-data', exact: true });
    await expect(link).toBeVisible();
    await link.tap();
    await expect(page.getByRole('heading', { name: 'ollama-data', exact: true })).toBeVisible();
    await page.getByRole('link', { name: 'View machine', exact: true }).tap();
    await expect(page).toHaveURL(new RegExp(machine + '$'));
    await expect(link).toBeVisible();
    expect(watch.pageErrors).toEqual([]);
  });
});

test('HSE-018: machine links and actions fit at double size', async ({ page, watch }) => {
  await page.setViewportSize({ width: 320, height: 740 });
  await page.addInitScript(() => localStorage.setItem('anima.typeface.ui', 'opendyslexic'));
  await page.goto(machine);
  const title = page.getByRole('heading', { name: 'gpu-box', exact: true });
  await expect(title).toBeVisible();
  await page.evaluate(async () => {
    document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  });
  const header = title.locator('xpath=ancestor::header');
  const readiness = page.getByRole('region', { name: 'Hosting readiness' });
  await expect(readiness).toBeVisible();
  await page.screenshot({ path: test.info().outputPath('large.png'), scale: 'css' });
  for (const region of [header, readiness]) {
    expect(await region.evaluate(el => el.scrollWidth <= el.clientWidth + 1)).toBe(true);
    const issues = await region.evaluate(root => Array.from(root.querySelectorAll('a, button, h2, h3, dt, dd')).flatMap(el => {
      const box = el.getBoundingClientRect();
      const small = el.matches('a, button') && (box.width < 44 || box.height < 44);
      return small || box.left < 0 || box.right > innerWidth || el.scrollWidth > el.clientWidth + 1 || el.scrollHeight > el.clientHeight + 1
        ? [[el.textContent.slice(0, 32), box.left, box.right, el.scrollWidth, el.clientWidth, el.scrollHeight, el.clientHeight]] : [];
    }));
    expect.soft(issues).toEqual([]);
  }
  expect(watch.pageErrors).toEqual([]);
});
