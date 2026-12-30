import type { Locator, Page, TestInfo } from '@playwright/test';
import { ANDROID, IPHONE, expectPhoneFrame } from '../../../gallery/code-phone/phone-frame';
import type { Row } from '../../../synthetic/fixtures';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';

const vnc = { enabled: true, port: 5900, username: null };

function gatedDevice(device: Row): Row {
  // The synthetic hub supplies a trusted SSH key for gpu-box only.
  if (device.id === DEVICE_IDS.gpuBox) {
    return { ...device, kind: 'hub', name: 'Hosted hub', rdp: { enabled: true, port: 3389 }, vnc };
  }
  if (device.id === DEVICE_IDS.nas) {
    const ssh = { enabled: true, port: 22, username: 'operator', auth: 'PRIVATE_KEY', credentialStored: false, hostKey: null };
    return { ...device, name: 'Unverified server', ssh, vnc };
  }
  return device;
}

test.use({
  hasTouch: true, reducedMotion: 'reduce',
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, {
      fixtures: loaded => ({ ...loaded, devices: loaded.devices.map(gatedDevice) }),
    });
    await hub.signIn();
    await use(hub);
  },
});

async function filteredRow(page: Page, name: string) {
  await page.goto('/devices');
  const search = page.getByRole('searchbox', { name: 'Search by name' });
  await expect(search).toBeVisible();
  await page.evaluate(async () => {
    if (innerWidth === 320) document.documentElement.style.fontSize = '200%';
    else document.documentElement.style.setProperty('--safe-block-end', '34px');
    await document.fonts.ready;
  });
  await search.tap();
  await page.keyboard.insertText(name);
  const row = page.getByRole('list', { name: 'Devices', exact: true }).getByRole('listitem');
  await expect(row).toHaveCount(1);
  await expect(row.getByRole('link')).toContainText(name);
  await expectPhoneFrame(page);
  await page.keyboard.press('Tab');
  await expect(page.getByRole('button', { name: 'Add device', exact: true })).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(row.getByRole('link')).toBeFocused();
  return row;
}

async function checkCpuLabel(page: Page) {
  const readings = page.getByRole('group', { name: 'Latest resource readings' });
  const label = readings.getByRole('button', { name: /^CPU:/ }).locator(':scope > span');
  await expect(label).toHaveText('CPU of its processors');
  const gap = await label.evaluate(async node => {
    await document.fonts.ready;
    const text = Array.from(node.childNodes).find(child => child.textContent === 'CPU');
    const note = node.querySelector('small')?.firstChild;
    if (!text || !(note instanceof Text)) throw new Error('Missing CPU label or note');
    const range = document.createRange();
    range.selectNodeContents(text);
    const cpu = range.getBoundingClientRect();
    const start = note.data.indexOf('of');
    range.setStart(note, start);
    range.setEnd(note, start + 2);
    return range.getBoundingClientRect().left - cpu.right;
  });
  expect(gap).toBeGreaterThan(1);
}

async function expectFocusRing(target: Locator) {
  await expect.poll(() => target.evaluate(el => {
    const rect = el.getBoundingClientRect();
    const style = getComputedStyle(el);
    const ring = parseFloat(style.outlineWidth) + parseFloat(style.outlineOffset);
    const nav = document.querySelector('#main-nav')?.getBoundingClientRect();
    const visible = el.matches(':focus-visible') && style.outlineStyle !== 'none' && ring > 0 && !!nav &&
      rect.top >= ring && rect.bottom + ring <= nav.top && rect.left >= ring && rect.right + ring <= innerWidth;
    return visible || { rect: rect.toJSON(), ring, navTop: nav?.top, focused: el.matches(':focus-visible') };
  })).toBe(true);
}

async function displayTarget(display: Locator) {
  return display.evaluate(el => {
    const { x, y, width, height, bottom } = el.getBoundingClientRect();
    const bar = document.querySelector('#main-nav')?.getBoundingClientRect();
    const hit = document.elementFromPoint(x + width / 2, y + height / 2);
    if (bar && bottom <= bar.top && width >= 44 && height >= 44 && el.contains(hit)) return true;
    const root = document.documentElement;
    return {
      x, y, width, height, bottom, navTop: bar?.top, viewportHeight: innerHeight,
      hit: hit?.tagName, hitClass: hit?.getAttribute('class'), hitLabel: hit?.closest('[aria-label]')?.getAttribute('aria-label'),
      hitsButton: el.contains(hit), focusVisible: el.matches(':focus-visible'),
      scrollY, maxScrollY: root.scrollHeight - innerHeight, scrollPadding: getComputedStyle(root).scrollPaddingBottom,
    };
  });
}

async function expectOpaque(target: Locator) {
  await expect(target).toBeVisible();
  // The tab content cross-fades around the readings. Check the whole chain across a paint.
  await expect.poll(() => target.evaluate(async el => {
    for (let frame = 0; frame < 2; frame++) {
      await new Promise(requestAnimationFrame);
      for (let node: Element | null = el; node; node = node.parentElement) {
        if (getComputedStyle(node).opacity !== '1') return false;
      }
    }
    return el.isConnected;
  })).toBe(true);
}

async function checkEnlargedMetrics(page: Page, info: TestInfo) {
  const readings = page.getByRole('group', { name: 'Latest resource readings' });
  const cpu = readings.getByRole('button', { name: /^CPU:/ });
  const week = page.getByRole('button', { name: '7 days', exact: true });
  await week.press(info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
  await expect(cpu).toBeFocused();
  await expectFocusRing(cpu);
  await expect.poll(() => displayTarget(cpu)).toBe(true);
  const memory = readings.getByRole('meter', { name: 'Memory' });
  for (const item of [week, memory, page.locator('.metrics time').first()]) {
    expect(await item.evaluate(el => {
      const card = el.closest('.metrics')?.getBoundingClientRect();
      const rect = el.getBoundingClientRect();
      return !!card && rect.left >= card.left && rect.right <= card.right && rect.right <= innerWidth;
    })).toBe(true);
  }
  await page.screenshot({ path: info.outputPath('hub-cpu.png'), scale: 'css' });
}

for (const [width, height, userAgent, theme] of [[320, 568, ANDROID, 'dark'], [390, 844, IPHONE, 'light']] as const) {
  test.describe('Filtered phone actions at ' + String(width) + 'px', () => {
    test.use({ userAgent, viewport: { width, height } });
    test.beforeEach(async ({ page }) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    });

    test('HMD-046: stale protocol flags cannot expose sessions on the hosted hub', async ({ page, hub, watch }, info) => {
      const row = await filteredRow(page, 'Hosted hub');
      await expect(row.getByRole('button', { includeHidden: true })).toHaveCount(0);
      await expectFocusRing(row.getByRole('link'));
      await page.screenshot({ path: info.outputPath('hub-row.png'), scale: 'css' });
      await page.keyboard.press('Tab');
      expect(await row.evaluate(el => el.contains(document.activeElement))).toBe(false);
      await row.getByRole('link').tap();
      const head = page.locator('.phone-device-head');
      await expect(head.getByRole('heading', { name: 'Hosted hub', exact: true })).toBeVisible();
      await expect(head.getByRole('button', { name: 'Copy address' })).toBeVisible();
      await expect(head.locator('.connect')).toHaveCount(0);
      await expectPhoneFrame(page);
      await expectOpaque(head);
      await expectOpaque(page.getByRole('group', { name: 'Latest resource readings' }));
      await page.screenshot({ path: info.outputPath('hub-overview.png'), scale: 'css' });
      if (width === 320) await checkEnlargedMetrics(page, info);
      await checkCpuLabel(page);
      expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(0);
      expect(hub.recording.where({ channel: 'tunnel' })).toHaveLength(0);
      expect(hub.recording.where({ channel: 'terminal' })).toHaveLength(0);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });

    test('RA-030: skip SSH without a trusted key and open only the offered display', async ({ page, hub, watch }, info) => {
      const row = await filteredRow(page, 'Unverified server');
      await expect(row.getByRole('button', { includeHidden: true })).toHaveCount(1);
      const display = row.getByRole('button', { name: 'VNC to Unverified server', exact: true });
      await page.keyboard.press('Tab');
      await expect(display).toBeFocused();
      await expect(display).toHaveText('');
      await expect(display.locator('svg')).toBeVisible();
      await page.screenshot({ path: info.outputPath('vnc-only.png'), scale: 'css' });
      await expect.poll(() => displayTarget(display)).toBe(true);
      await expectFocusRing(display);
      await page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
      await expectFocusRing(display);
      await page.screenshot({ path: info.outputPath('vnc-settled.png'), scale: 'css' });
      expect(await displayTarget(display)).toBe(true);
      await expect(row.getByText('Unverified server', { exact: true })).toBeInViewport({ ratio: 1 });
      expect(hub.recording.where({ operation: 'StartSession' })).toHaveLength(0);
      await display.tap();
      await expect.poll(() => hub.recording.where({ channel: 'tunnel', operation: 'ticket accepted' }).length).toBe(1);
      const starts = hub.recording.where({ operation: 'StartSession' });
      expect(starts).toHaveLength(1);
      expect(starts[0]?.variables).toMatchObject({ input: { deviceId: DEVICE_IDS.nas, protocol: 'VNC' } });
      expect(hub.recording.where({ channel: 'terminal' })).toHaveLength(0);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
