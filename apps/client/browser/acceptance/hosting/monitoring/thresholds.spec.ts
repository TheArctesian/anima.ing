import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';
import { onOperations } from '../../../gallery/steps';

test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });

const observation = {
  id: 'cpu-rule', revision: 'revision-1', metric: 'CPU', thresholdBasisPoints: 7550,
  incident: { id: 'cpu-incident', openedWindowEnd: '2026-12-01T08:00:00Z' },
  deliveryMuted: true, muteUntil: '2026-12-02T08:30:00Z',
  evidence: {
    state: 'ABOVE', windowEnd: '2026-12-01T08:03:00Z', observedAt: '2026-12-01T08:03:10Z',
    expectedSlots: 18, observedSlots: 18, minuteMeansPercent: [91, 89, 87],
  },
};

async function observations(page: Page) {
  let reads = 0;
  await onOperations(page, ['DeviceThresholdMachineAlerts'], route => {
    const request = route.request().postDataJSON() as { variables: unknown };
    expect(request.variables).toEqual({ device: DEVICE_IDS.gpuBox });
    reads += 1;
    if (reads === 1 || reads === 4) {
      return route.fulfill({ json: { errors: [{ message: 'Unavailable', extensions: { code: 'FORBIDDEN' } }] } });
    }
    return route.fulfill({ json: { data: { deviceThresholdAlerts: reads === 2 ? [] : [observation] } } });
  });
  return () => reads;
}

async function tabToDisclosure(page: Page, panel: Locator) {
  await panel.getByRole('heading').focus();
  await page.keyboard.press('Tab');
  const disclosure = panel.getByRole('button', { name: 'Read thresholds' });
  await expect(disclosure).toBeFocused();
  await expect(disclosure).toHaveCSS('outline-style', 'solid');
}

for (const width of [320, 1280]) {
  test('H125: recover unavailable threshold observations and refresh an empty result at ' + String(width) + 'px', async ({ page, watch }) => {
    const phone = width === 320;
    await page.setViewportSize({ width, height: 740 });
    await page.addInitScript(narrow => {
      localStorage.setItem('anima.theme', narrow ? 'dark' : 'light');
      if (narrow) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
    }, phone);
    await page.clock.setFixedTime(Date.parse('2026-12-01T08:04:00Z'));
    const reads = await observations(page);
    await page.goto('/hosting/machines/' + DEVICE_IDS.gpuBox);
    const panel = page.getByRole('region', { name: 'CPU & memory thresholds' });
    const activate = async (name: string) => {
      const button = panel.getByRole('button', { name, exact: true });
      if (phone) await button.tap();
      else await button.press('Enter');
    };
    const capture = async (name: string) => {
      await page.evaluate(() => document.fonts.ready);
      await panel.evaluate(node => node.scrollIntoView({ block: 'center' }));
      await page.screenshot({ path: test.info().outputPath(name), scale: 'css', animations: 'disabled' });
    };
    await expect(panel).toBeVisible();
    expect(reads()).toBe(0);
    if (!phone) await tabToDisclosure(page, panel);
    await activate('Read thresholds');
    await expect(panel.getByRole('status')).toHaveText('Threshold observations are unavailable for this device.');
    await capture('retry.png');
    await activate('Read again');
    await expect(panel.getByRole('status')).toHaveText('No threshold rules for this device.');
    const refresh = panel.getByRole('button', { name: 'Refresh' });
    await expect(panel.getByRole('heading')).toBeFocused();
    if (!phone) {
      await page.keyboard.press('Tab');
      await expect(refresh).toBeFocused();
    }
    await activate('Refresh');
    const rule = panel.getByRole('article');
    await expect(rule).toContainText('Above threshold');
    await expect(rule).toContainText('75.5%');
    await expect(rule).toContainText('18 of 18');
    await expect(rule).toContainText('Open since');
    await expect(rule).toContainText('Until');
    await capture('incident.png');
    if (!phone) {
      await expect(refresh).toBeFocused();
      await page.keyboard.press('Tab');
      await expect(panel.getByRole('button', { name: 'Hide thresholds' })).toBeFocused();
    }
    expect(await panel.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
    await activate('Refresh');
    await expect(panel.getByRole('status')).toHaveText('Threshold observations are unavailable for this device.');
    await expect(rule).toHaveCount(0);
    if (!phone) await expect(panel.getByRole('heading')).toBeFocused();
    await activate('Hide thresholds');
    await expect(panel.getByRole('button', { name: 'Read thresholds' })).toHaveAttribute('aria-expanded', 'false');
    expect(reads()).toBe(4);
    expect(watch.pageErrors).toEqual([]);
  });
}
