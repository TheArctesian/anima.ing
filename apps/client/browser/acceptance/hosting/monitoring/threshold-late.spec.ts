import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const partial = {
  id: 'memory-rule', revision: 'revision-1', metric: 'MEMORY', thresholdBasisPoints: 9000,
  incident: null, deliveryMuted: false, muteUntil: null,
  evidence: {
    state: 'UNKNOWN', windowEnd: '2026-12-11T20:00:00Z', observedAt: '2026-12-11T20:00:20Z',
    expectedSlots: 18, observedSlots: 6, minuteMeansPercent: [0, null, null],
  },
};

async function delayedRead(page: Page) {
  let release!: () => void;
  const held = new Promise<void>(resolve => { release = resolve; });
  const reads: unknown[] = [];
  await onOperations(page, ['DeviceThresholdMachineAlerts'], async route => {
    reads.push((route.request().postDataJSON() as { variables: unknown }).variables);
    if (reads.length === 1) {
      await held;
      return route.fulfill({ headers: { 'x-threshold-read': '1' }, json: { data: { deviceThresholdAlerts: [] } } });
    }
    if (reads.length === 2) {
      return route.fulfill({ json: { errors: [{ message: 'Unavailable', extensions: { code: 'FORBIDDEN' } }] } });
    }
    return route.fulfill({ json: { data: { deviceThresholdAlerts: [partial] } } });
  });
  return { reads, release };
}

async function reopen(page: Page, panel: Locator, reads: unknown[], tab: string) {
  const open = panel.getByRole('button', { name: 'Read thresholds' });
  const hide = panel.getByRole('button', { name: 'Hide thresholds' });
  await open.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  expect(reads).toEqual([]);
  await open.press('Enter');
  await expect.poll(() => reads.length).toBe(1);
  await expect(panel.getByRole('status', { name: 'Reading threshold observations' })).toBeVisible();
  await expect(hide).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(open).toHaveAttribute('aria-expanded', 'false');
  await expect(open).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(hide).toHaveAttribute('aria-expanded', 'true');
  await expect(panel.getByRole('status')).toHaveText('Threshold observations are unavailable for this device.');
  await page.keyboard.press(tab);
  await expect(panel.getByRole('button', { name: 'Read again' })).toBeFocused();
}

for (const [width, theme] of [[390, 'dark'], [1280, 'light']] as const) {
  test.describe('Threshold read at ' + String(width) + 'px', () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: width === 390 });
    test('H125: a late empty report cannot replace the reopened threshold error or steal retry focus', async ({ page, watch }, info) => {
      await page.addInitScript(mode => localStorage.setItem('anima.theme', mode), theme);
      const { reads, release } = await delayedRead(page);
      await page.goto('/hosting/machines/' + DEVICE_IDS.gpuBox);
      const panel = page.getByRole('region', { name: 'CPU & memory thresholds' });
      const retry = panel.getByRole('button', { name: 'Read again' });
      const tab = info.project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
      try {
        await reopen(page, panel, reads, tab);
        const late = page.waitForResponse(response => response.headers()['x-threshold-read'] === '1');
        release();
        expect(await (await late).finished()).toBeNull();
      } finally {
        release();
      }
      await page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
      await expect(panel.getByRole('status')).toHaveText('Threshold observations are unavailable for this device.');
      await expect(retry).toBeFocused();
      await expect(retry).toHaveCSS('outline-style', 'solid');
      await expect(retry).toBeInViewport({ ratio: 1 });
      expect(await retry.evaluate(node => {
        const box = node.getBoundingClientRect();
        const style = getComputedStyle(node);
        const ring = parseFloat(style.outlineOffset) + parseFloat(style.outlineWidth);
        const nav = document.querySelector('#main-nav')?.getBoundingClientRect();
        return box.bottom + ring <= (nav && nav.width > nav.height ? nav.top : innerHeight)
          && node.contains(document.elementFromPoint(box.left + box.width / 2, box.bottom - 2));
      })).toBe(true);
      await page.screenshot({ path: info.outputPath('late-empty.png'), scale: 'css', animations: 'disabled' });
      await page.keyboard.press('Enter');
      const rule = panel.getByRole('article');
      await expect(rule).toContainText('Memory');
      await expect(rule).toContainText('Incomplete evidence');
      await expect(rule).toContainText('6 of 18');
      await expect(rule.getByText('0%', { exact: true })).toBeVisible();
      await expect(rule.getByLabel('Unavailable summary')).toHaveCount(2);
      await expect(retry).toHaveCount(0);
      const heading = panel.getByRole('heading', { name: 'CPU & memory thresholds' });
      await expect(heading).toBeFocused();
      await expect(heading).toHaveCSS('outline-style', 'solid');
      await expect(heading).toBeInViewport({ ratio: 1 });
      await rule.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
      await page.screenshot({ path: info.outputPath('partial-memory.png'), scale: 'css', animations: 'disabled' });
      expect(reads).toEqual(Array(3).fill({ device: DEVICE_IDS.gpuBox }));
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
