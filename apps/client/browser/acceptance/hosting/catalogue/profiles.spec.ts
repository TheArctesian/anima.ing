import type { Locator, Page } from '@playwright/test';
import type { HardwareProfilesQuery } from '../../../../src/lib/hub/generated/graphql';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce' });

const notice = 'For Anima OS only. The profile adds the firmware and the drivers of one GPU vendor to the system of an Anima OS computer.';
const hardwareProfiles: HardwareProfilesQuery['hardwareProfiles'] = [
  { name: 'amd', vendor: 'AMD', pciVendor: '0x1002', firmware: ['amdgpu', 'radeon'], graphicsPackages: [], reviewed: true, notice },
  { name: 'intel', vendor: 'Intel', pciVendor: '0x8086', firmware: ['i915', 'xe'], graphicsPackages: ['intel-media-driver'], reviewed: false, notice },
];

async function failedRead(page: Page) {
  let reads = 0;
  let ready = false;
  let release!: () => void;
  const pending = new Promise<void>(resolve => { release = resolve; });
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query } = route.request().postDataJSON() as { query: string };
    if (!query.includes('query HardwareProfiles')) return route.fallback();
    reads++;
    if (ready) return route.fulfill({ json: { data: { hardwareProfiles } } });
    await pending;
    return route.fulfill({ json: { errors: [{ message: 'Profiles temporarily unavailable.', extensions: { code: 'CONFLICT' } }] } });
  });
  return { release, reads: () => reads, recover: () => { ready = true; } };
}

async function show(page: Page, target: Locator, name: string) {
  await target.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await expect(target).toBeInViewport({ ratio: 1 });
  expect(await target.evaluate(node => {
    const box = node.getBoundingClientRect();
    return node.scrollWidth <= node.clientWidth && [box.top + 2, box.bottom - 2].every(y =>
      node.contains(document.elementFromPoint(box.left + box.width / 2, y)));
  })).toBe(true);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

for (const width of [320, 390, 1280]) {
  for (const theme of ['light', 'dark']) {
    const phone = width < 768;
    test.describe('AOS-051 ' + String(width) + 'px ' + theme, () => {
      test.use({ viewport: { width, height: 844 }, hasTouch: phone });

      test('read hardware profiles after retry and keep the facts with each GPU', async ({ page, watch }) => {
        await page.addInitScript(settings => {
          localStorage.setItem('anima.theme', settings.theme);
          if (settings.width === 320) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
        }, { width, theme });
        const request = await failedRead(page);
        await page.goto('/hosting/catalogue');
        const profiles = page.getByRole('region', { name: 'Hardware profiles' });
        try {
          await expect(profiles.getByRole('status', { name: 'Loading the hardware profiles' })).toBeVisible();
          await page.evaluate(async large => {
            if (large) document.documentElement.style.fontSize = '200%';
            await document.fonts.ready;
          }, width === 320);
        } finally {
          request.release();
        }
        await expect(profiles.getByRole('alert')).toContainText('Profiles temporarily unavailable.');
        const retry = profiles.getByRole('button', { name: 'Try again' });
        await show(page, retry, 'retry');
        const failedReads = request.reads();
        request.recover();
        if (phone) await retry.tap();
        else await retry.press('Enter');
        await expect(profiles.getByText(notice)).toBeVisible();
        await expect(profiles.getByRole('button')).toHaveCount(0);
        const table = profiles.getByRole('table', { name: 'The GPU hardware profiles of Anima OS' });
        if (phone) {
          await expect(table).toHaveCount(0);
          const amd = profiles.getByRole('article', { name: 'AMD amd' });
          const intel = profiles.getByRole('article', { name: 'Intel intel' });
          await expect(amd.getByRole('definition')).toHaveText(['0x1002', 'amdgpu, radeon', 'None', 'Reviewed by Anima']);
          await expect(intel.getByRole('definition')).toHaveText(['0x8086', 'i915, xe', 'intel-media-driver', 'Not reviewed']);
          await expect(intel.getByRole('term')).toHaveText(['PCI vendor', 'Firmware', 'Graphics packages', 'Review']);
          const lines = await intel.evaluate(node => Array.from(node.querySelectorAll('dt'), term =>
            Math.round(term.getBoundingClientRect().height / Number.parseFloat(getComputedStyle(term).lineHeight))));
          expect(lines).toHaveLength(4);
          expect(Math.max(...lines)).toBeLessThanOrEqual(2);
          await show(page, intel, 'profiles');
        } else {
          await expect(profiles.getByRole('article')).toHaveCount(0);
          await expect(table.getByRole('columnheader')).toHaveText(['Profile', 'PCI vendor', 'Firmware', 'Graphics packages', 'Review']);
          await expect(table.getByRole('row', { name: /Intel/ }).getByRole('cell')).toHaveText(['0x8086', 'i915, xe', 'intel-media-driver', 'Not reviewed']);
          await show(page, table, 'profiles');
        }
        expect(request.reads()).toBe(failedReads + 1);
        expect(watch.pageErrors).toEqual([]);
      });
    });
  }
}
