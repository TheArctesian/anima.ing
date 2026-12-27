import { expect, test } from '../../test-hub';
import { DEVICE_IDS } from '../screens';
import { HUB_ORIGIN } from '../../synthetic/access';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

const machine = '/hosting/machines/' + DEVICE_IDS.gpuBox;
const volume = '/hosting/storage/' + DEVICE_IDS.gpuBox + '/volume?volume=';

for (const [width, scale] of [[320, 200], [390, 100], [1280, 100]] as const) {
  test('H105: inspect attached storage at ' + String(width) + 'px', async ({ page, watch }) => {
    await page.setViewportSize({ width, height: 844 });
    await page.addInitScript(light => {
      localStorage.setItem('anima.theme', light ? 'light' : 'dark');
      if (!light) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
    }, width === 390);
    await page.goto(volume + 'ollama-data');
    const panel = page.getByRole('region', { name: 'Volume details' });
    await expect(panel).toContainText('Some consumer identities are unavailable.');
    await page.evaluate(async size => {
      document.documentElement.style.fontSize = String(size) + '%';
      await document.fonts.ready;
    }, scale);
    await expect(panel).toContainText('Attached');
    await expect(panel).toContainText('232.9MB');
    const consumer = panel.getByRole('link', { name: 'ollama', exact: true });
    await expect(consumer).toHaveAttribute('href', new RegExp(machine + '/containers/'));
    await expect(panel.getByRole('link', { name: 'View machine' })).toHaveAttribute('href', machine);
    await page.screenshot({ path: test.info().outputPath('detail.png'), scale: 'css' });
    const issues = await panel.evaluate(root => Array.from(root.querySelectorAll('a, button, dl, dt, dd, h2, h3, p, section, aside')).flatMap(el => {
      const box = el.getBoundingClientRect();
      const small = innerWidth < 768 && el.matches('a, button') && (box.height < 44 || box.width < 44);
      return small || box.left < 0 || box.right > innerWidth || el.scrollWidth > el.clientWidth + 1
        ? [el.tagName + ':' + el.textContent.slice(0, 18) + ':' + String(Math.round(box.height))] : [];
    }));
    expect(issues).toEqual([]);
    await panel.getByRole('link', { name: 'Back to Storage' }).tap();
    await expect(page).toHaveURL(/\/hosting\/storage$/);
    expect(watch.pageErrors).toEqual([]);
  });
}

test('H105: keyboard retry after a failed volume read returns to Refresh', async ({ page, watch }) => {
  let failed = true;
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const wire = route.request().postDataJSON() as { query: string };
    if (!failed || !wire.query.includes('query HostingVolumeDetail')) return route.fallback();
    return route.fulfill({ json: { errors: [{ message: 'Volume report unavailable.', extensions: { code: 'CONFLICT' } }] } });
  });
  await page.goto(volume + 'old-data');
  const panel = page.getByRole('region', { name: 'Volume details' });
  const retry = panel.getByRole('button', { name: 'Try again' });
  await expect(retry).toBeVisible();
  failed = false;
  await retry.press('Enter');
  await expect(panel).toContainText('Reported unused');
  await expect(panel).toContainText('Machine cleanup keeps this volume.');
  await expect(panel).toContainText('No consumer identified in this read.');
  await expect(panel.getByRole('button', { name: 'Refresh' })).toBeFocused();
  expect(watch.pageErrors).toEqual([]);
});

test('H105: a missing volume and an older hub keep navigation available', async ({ page, watch }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto(volume + 'not-in-the-report');
  const panel = page.getByRole('region', { name: 'Volume details' });
  await expect(panel).toContainText('No matching volume on this machine.');
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const wire = route.request().postDataJSON() as { query: string };
    if (!wire.query.includes('query HostingVolumeDetail')) return route.fallback();
    return route.fulfill({ json: { errors: [{ message: 'Unknown field "observedConsumers" on type "ContainerVolume".' }] } });
  });
  await panel.getByRole('button', { name: 'Refresh' }).tap();
  await expect(panel).toContainText('Update the Hub to read volume details and consumer identities.');
  await expect(panel.getByRole('alert')).toHaveCount(0);
  await expect(panel.getByRole('link', { name: 'View machine' })).toHaveAttribute('href', machine);
  await page.goto(volume);
  await expect(panel).toContainText('Choose a volume from Storage.');
  await expect(panel.getByRole('link', { name: 'Back to Storage' })).toHaveAttribute('href', '/hosting/storage');
  expect(watch.pageErrors).toEqual([]);
});

test('H105: conflicting references preserve unknown use until a fresh report arrives', async ({ page, watch }, info) => {
  await page.setViewportSize({ width: 320, height: 844 });
  const missing = 'orphan-worker-' + 'x'.repeat(62);
  const containerId = '30da741eb852fc96'.repeat(4);
  let conflicting = true;
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const wire = route.request().postDataJSON() as { query: string };
    if (!conflicting || !wire.query.includes('query HostingVolumeDetail')) return route.fallback();
    const report = {
      name: 'ollama-data', driver: '', size: 'N/A', containerCount: 0,
      containers: ['ollama', missing], observedConsumers: [{ containerId, name: 'ollama' }],
    };
    return route.fulfill({ json: { data: { containerStorage: { volumes: [report] } } } });
  });
  await page.goto(volume + 'ollama-data');
  const panel = page.getByRole('region', { name: 'Volume details' });
  const warning = panel.getByText('The reported reference count and the observed consumers disagree.');
  await expect(warning).toBeVisible();
  await page.evaluate(async () => {
    document.documentElement.style.fontSize = '200%';
    await document.fonts.ready;
  });
  await expect(panel).toContainText('Use unknown');
  await expect(panel).not.toContainText('Reported unused');
  await expect(panel.getByText('Not reported', { exact: true })).toHaveCount(2);
  await expect(panel.getByRole('complementary', { name: 'Retention' })).toContainText('Machine cleanup keeps this volume.');
  const consumers = panel.getByRole('region', { name: 'Observed consumers' });
  await expect(consumers.getByRole('link')).toHaveCount(1);
  await expect(consumers.getByRole('link', { name: 'ollama' })).toHaveAttribute('href', machine + '/containers/' + containerId);
  const orphan = consumers.getByRole('listitem').filter({ hasText: missing });
  await expect(orphan).toContainText('ID unavailable');
  await expect(orphan.getByRole('link')).toHaveCount(0);
  await orphan.scrollIntoViewIfNeeded();
  expect(await orphan.evaluate(el => el.scrollWidth <= el.clientWidth + 1 && el.getBoundingClientRect().right <= innerWidth)).toBe(true);
  await page.screenshot({ path: info.outputPath('conflict.png') });
  conflicting = false;
  await panel.getByRole('button', { name: 'Refresh' }).tap();
  await expect(panel).toContainText('Some consumer identities are unavailable.');
  await expect(panel).toContainText('Attached');
  await expect(warning).toHaveCount(0);
  await expect(orphan).toHaveCount(0);
  expect(watch.pageErrors).toEqual([]);
});
