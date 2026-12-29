import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { onOperations } from '../../../gallery/steps';
import { DEVICE_IDS } from '../../screens';
import { readings } from '../fixtures/readings';

test.use({ signedIn: true, reducedMotion: 'reduce' });

async function partialInventory(page: Page) {
  // Atlas has two containers belonging to one application. The second machine is online but slow.
  await readings(page, 'current');
  const ssh = { enabled: true, credentialStored: true, hostKey: { __typename: 'HostKey' } };
  const nodes = [
    { id: DEVICE_IDS.gpuBox, name: 'atlas', os: 'LINUX' },
    { id: DEVICE_IDS.macMini, name: 'mini', os: 'MACOS' },
  ];
  const edges = nodes.map(node => ({ node: { ...node, ssh, status: 'UP', metricsSource: 'DAEMON', readings: null } }));
  const pageInfo = { hasNextPage: false, endCursor: null };
  await onOperations(page, ['HostingMachines'], route => route.fulfill({ json: { data: { devices: { edges, pageInfo } } } }));
  let release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  const reads = { atlas: 0, mini: 0 };
  await onOperations(page, ['Containers'], async route => {
    const { variables } = route.request().postDataJSON() as { variables: { deviceId: string } };
    if (variables.deviceId !== DEVICE_IDS.macMini) {
      reads.atlas++;
      return route.fallback();
    }
    if (++reads.mini === 1) {
      await held;
      return route.fulfill({ json: { errors: [{ message: 'Inventory unavailable.', extensions: { code: 'CONFLICT' } }] } });
    }
    return route.fulfill({ json: { data: { containers: [] } } });
  });
  return { reads, release };
}

async function keyboardOutline(refresh: Locator) {
  await expect(refresh).toBeFocused();
  await expect(refresh).toBeInViewport({ ratio: 1 });
  await expect.poll(() => refresh.evaluate(node => {
    const style = getComputedStyle(node);
    return node.matches(':focus-visible') && style.outlineStyle !== 'none' && parseFloat(style.outlineWidth) > 0;
  })).toBe(true);
}

async function checkPending(summary: Locator) {
  const group = summary.locator('div').filter({ hasText: 'Docker readable' });
  await expect(group.locator('dd')).toHaveText(['1', '· Still checking']);
  await expect.poll(() => group.evaluate(row => {
    const [label, count, pending] = Array.from(row.children, child => child.getBoundingClientRect());
    if (!label || !count || !pending) return false;
    const gap = label.left - count.right;
    return gap >= 0 && gap <= parseFloat(getComputedStyle(row).columnGap) + 1
      && pending.left >= label.right && pending.top < label.bottom && count.top < label.bottom;
  })).toBe(true);
}

async function toolbarOffset(summary: Locator) {
  const toolbar = summary.page().getByRole('toolbar', { name: /Find by name or ID/ });
  const [bar, totals] = await Promise.all([toolbar.boundingBox(), summary.boundingBox()]);
  if (!bar || !totals) throw new Error('Missing Machines toolbar or totals');
  return bar.y - totals.y;
}

async function capturePhoneCount(count: Locator, summary: Locator, path: string) {
  await count.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(count).toBeInViewport({ ratio: 1 });
  await count.page().screenshot({ path, scale: 'css' });
  await expect.poll(() => count.evaluate(cell => {
    const box = cell.getBoundingClientRect();
    const nav = document.querySelector('#main-nav')?.getBoundingClientRect();
    const x = box.left + box.width / 2;
    const hits = [box.top + 1, box.bottom - 1].map(y => document.elementFromPoint(x, y));
    const clear = !!nav && box.top >= 0 && box.bottom <= nav.top && box.left >= 0 && box.right <= innerWidth;
    // MachineList stretches the row's inspection button across the count.
    const inspect = cell.closest('tr')?.querySelector('button.inspect[aria-label="Inspect mini"]');
    if (clear && hits.every(hit => cell.contains(hit) || hit === inspect)) return 'visible';
    return { rect: box.toJSON(), nav: nav?.top, hits: hits.map(hit => hit?.outerHTML.slice(0, 100)) };
  })).toBe('visible');
  await summary.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
}

for (const [width, theme] of [[1280, 'light'], [390, 'dark']] as const) {
  test.describe('Machines at ' + String(width) + 'px', () => {
    const phone = width === 390;
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });

    test('HSE-017 distinguish missing inventory from zero until a fleet refresh', async ({ page, watch }, info) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      const { reads, release } = await partialInventory(page);
      const summary = page.locator('dl[aria-label="Hosting readiness"]');
      const online = summary.locator('div').filter({ hasText: 'Monitored online' }).locator('dd');
      const docker = summary.locator('div').filter({ hasText: 'Docker readable' }).locator('dd');
      const total = page.locator('dl[aria-label="Hosting readiness"] + span');
      const mini = page.locator('tr').filter({ has: page.getByRole('link', { name: 'mini', exact: true }) });
      const count = mini.locator('td[data-label="Applications"]');
      const refresh = page.getByRole('button', { name: 'Refresh', exact: true });
      let checkingOffset: number;
      try {
        await page.goto('/hosting/machines');
        await expect(online).toHaveText('2 of 2');
        await checkPending(summary);
        await expect(total).toHaveText(/^1\s*application observed$/);
        await expect(count).toHaveText('Reading');
        await page.evaluate(() => document.fonts.ready);
        checkingOffset = await toolbarOffset(summary);
        await page.screenshot({ path: info.outputPath('checking.png'), scale: 'css' });
        if (phone) await capturePhoneCount(count, summary, info.outputPath('checking-count.png'));
      } finally {
        release();
      }
      await expect(count).toHaveAccessibleName('Applications: Not read');
      await expect(mini.getByText('Docker unavailable')).toBeVisible();
      await expect(docker).toHaveText(['1']);
      expect(Math.abs(await toolbarOffset(summary) - checkingOffset)).toBeLessThan(1);
      await expect(total).toHaveText(/^1\s*application observed$/);
      await expect(total).toBeInViewport({ ratio: 1 });
      if (!phone) {
        await page.getByRole('combobox', { name: 'Sort', exact: true }).focus();
        await page.keyboard.press(info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
        await keyboardOutline(refresh);
      }
      await page.screenshot({ path: info.outputPath('incomplete.png'), scale: 'css' });
      if (phone) await capturePhoneCount(count, summary, info.outputPath('incomplete-count.png'));
      if (phone) await refresh.tap();
      else await page.keyboard.press('Enter');
      await expect(count).toHaveText('0');
      await expect(mini.getByText('Docker readable')).toBeVisible();
      await expect(docker).toHaveText(['2']);
      await expect(online).toHaveText('2 of 2');
      await expect(total).toHaveText(/^1\s*application$/);
      await expect(total).toBeInViewport({ ratio: 1 });
      if (!phone) await keyboardOutline(refresh);
      await page.screenshot({ path: info.outputPath('complete.png'), scale: 'css' });
      if (phone) await capturePhoneCount(count, summary, info.outputPath('complete-count.png'));
      expect(reads).toEqual({ atlas: 2, mini: 2 });
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
