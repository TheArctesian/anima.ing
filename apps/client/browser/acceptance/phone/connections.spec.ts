import { expect, test } from '../../test-hub';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { DEVICE_IDS, openDevices } from '../screens';

test.use({
  reducedMotion: 'reduce', hasTouch: true,
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, {
      fixtures: loaded => ({
        ...loaded,
        devices: loaded.devices.map(device => device.id === DEVICE_IDS.gpuBox
          ? { ...device, vnc: { enabled: true, port: 5900, username: null } }
          : device),
      }),
    });
    await hub.signIn();
    await use(hub);
  },
});

test('DS-07: phone connection actions match the desktop icons and open the selected session', async ({ page, hub, watch }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await openDevices(page);
  await page.getByRole('button', { name: 'Map', exact: true }).click();
  await page.getByRole('button', { name: 'List', exact: true }).click();
  const labels = ['SSH to gpu-box', 'RDP to win-desktop', 'VNC to mac-mini'];
  const action = (name: string) => page.getByRole('button', { name, exact: true });
  const shape = (name: string) => action(name).locator('svg').evaluate(svg => svg.innerHTML);
  const icons = await Promise.all(labels.map(shape));
  expect(new Set(icons).size).toBe(3);

  for (const width of [390, 320]) {
    await page.setViewportSize({ width, height: 844 });
    await expect(page.locator('.phone-devices')).toBeVisible();
    await expect(page.getByRole('table', { name: 'Devices' })).toHaveCount(0);
    for (const [index, name] of labels.entries()) {
      const button = action(name);
      await expect(button).toHaveText('');
      await expect(button.locator('svg')).toBeVisible();
      expect(await shape(name)).toEqual(icons[index]);
      const box = await button.boundingBox();
      expect(box?.width).toBeGreaterThanOrEqual(44);
      expect(box?.height).toBeGreaterThanOrEqual(44);
    }
    const terminal = action('SSH to gpu-box');
    const screen = action('VNC to gpu-box');
    await expect(screen).toHaveText('');
    expect(await shape('VNC to gpu-box')).toBe(icons[2]);
    const first = await terminal.boundingBox();
    const second = await screen.boundingBox();
    if (!first || !second) throw new Error('Missing connection buttons');
    expect(first.x + first.width).toBeLessThanOrEqual(second.x);
    expect(first.y).toBe(second.y);
    expect(second.x + second.width).toBeLessThanOrEqual(width);
    await page.screenshot({ path: test.info().outputPath('connections-' + String(width) + '.png'), animations: 'disabled', scale: 'css' });
  }
  expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(0);
  await action('SSH to gpu-box').tap();
  await expect.poll(() => hub.recording.where({ operation: 'StartSession' }).length).toBe(1);
  const starts = hub.recording.where({ operation: 'StartSession' });
  expect(starts[0]?.variables).toMatchObject({ input: { deviceId: DEVICE_IDS.gpuBox, protocol: 'SSH' } });
  expect(watch.pageErrors).toEqual([]);
});

for (const width of [320, 390, 600]) {
  test('DS-07: search and add share the first row at ' + String(width) + 'px', async ({ page, watch }) => {
    await page.setViewportSize({ width, height: 844 });
    await page.addInitScript(light => localStorage.setItem('anima.theme', light ? 'light' : 'dark'), width === 600);
    await page.goto('/devices');
    const rows = page.locator('.phone-devices');
    await expect(rows).toBeVisible();
    const head = page.locator('.phone-devices-head');
    const heading = head.getByRole('heading', { name: 'Devices', exact: true });
    await expect(heading).toHaveCSS('position', 'absolute');
    expect((await heading.boundingBox())?.height).toBeLessThanOrEqual(1);
    const add = head.getByRole('button', { name: 'Add device' });
    const search = head.getByRole('searchbox', { name: 'Search by name' });
    const field = await head.locator('.phone-search').boundingBox();
    const plus = await add.boundingBox();
    if (!field || !plus) throw new Error('Missing phone header controls');
    expect(field.x + field.width).toBeLessThan(plus.x);
    expect(plus.width).toBeGreaterThanOrEqual(44);
    expect(plus.height).toBeGreaterThanOrEqual(44);
    expect(Math.abs(field.y + field.height / 2 - plus.y - plus.height / 2)).toBeLessThan(1);
    await expect(page.locator('details.history')).toBeVisible();
    expect(await rows.evaluate(node => {
      const history = document.querySelector('details.history');
      return history && history.getBoundingClientRect().top >= node.getBoundingClientRect().bottom;
    })).toBe(true);
    await page.screenshot({ path: test.info().outputPath('search-' + String(width) + '.png'), scale: 'css', animations: 'disabled' });
    await search.focus();
    await page.keyboard.press('Tab');
    await expect(add).toBeFocused();
    await add.tap();
    await expect(page.getByRole('dialog', { name: 'Add device' })).toBeVisible();
    expect(watch.pageErrors).toEqual([]);
  });
}

for (const [width, theme] of [[320, 'dark'], [390, 'light']] as const) {
  test(`DS-14: search for a dual-protocol device and tap its display at ${width}px`, async ({ page, hub, watch }, info) => {
    await page.setViewportSize({ width, height: width === 320 ? 568 : 844 });
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await page.goto('/devices');
    const search = page.getByRole('searchbox', { name: 'Search by name' });
    const add = page.getByRole('button', { name: 'Add device', exact: true });
    await expect(page.locator('.phone-devices')).toBeVisible();
    if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    await search.fill('gpu-box');
    await expect(page).toHaveURL(url => url.searchParams.get('q') === 'gpu-box');
    await expect(page.locator('.phone-devices .dev')).toHaveCount(1);
    await expect(search).toBeFocused();
    await page.evaluate(() => document.fonts.ready.then(() => undefined));
    await page.screenshot({ path: info.outputPath('filtered.png'), animations: 'disabled', scale: 'css' });
    const terminal = page.getByRole('button', { name: 'SSH to gpu-box' });
    const display = page.getByRole('button', { name: 'VNC to gpu-box' });
    for (const button of [add, terminal, display]) {
      await expect(button).toHaveText('');
      await expect(button.locator('svg')).toBeVisible();
      await expect(button).toBeInViewport({ ratio: 0.99 });
      const target = await button.evaluate(node => {
        const box = node.getBoundingClientRect();
        const reachable = [0.1, 0.9].every(x => [0.1, 0.9].every(y =>
          node.contains(document.elementFromPoint(box.x + box.width * x, box.y + box.height * y))));
        return { width: box.width, height: box.height, reachable };
      });
      expect(target.width).toBeGreaterThanOrEqual(44);
      expect(target.height).toBeGreaterThanOrEqual(44);
      expect(target.reachable).toBe(true);
    }
    expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(0);
    await display.tap();
    await expect.poll(() => hub.recording.where({ operation: 'StartSession' }).length).toBe(1);
    const [start] = hub.recording.where({ operation: 'StartSession' });
    expect(start?.variables).toMatchObject({ input: { deviceId: DEVICE_IDS.gpuBox, protocol: 'VNC' } });
    expect(watch.pageErrors).toEqual([]);
  });
}
