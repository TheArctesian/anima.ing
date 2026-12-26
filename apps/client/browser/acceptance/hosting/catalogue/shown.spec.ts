import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';
import { ADDRESS, installFixture, SAMPLE } from './shown.fixture';

test.use({ signedIn: true, reducedMotion: 'reduce' });

type Activate = (target: Locator) => Promise<void>;

async function capture(page: Page, target: Locator, name: string) {
  await target.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
  await expect(target).toBeInViewport({ ratio: 1 });
  expect(await target.evaluate(node => {
    const rect = node.getBoundingClientRect();
    const touch = window.innerWidth >= 768 || !node.matches('button, a') || rect.height >= 44;
    return touch && node.clientWidth >= node.scrollWidth && [rect.top + 2, rect.bottom - 2].every(y =>
      node.contains(document.elementFromPoint(rect.left + rect.width / 2, y)));
  })).toBe(true);
}

async function checkPlan(page: Page, activate: Activate, fixed: boolean, release: () => void) {
  const plan = page.getByRole('region', { name: 'Target plan' });
  const read = plan.getByRole('button', { name: 'Read plan' });
  if (fixed) {
    await expect(plan.getByText('nas', { exact: true })).toBeVisible();
    await expect(plan.getByRole('combobox')).toHaveCount(0);
  } else {
    await expect(read).toHaveAttribute('aria-disabled', 'true');
    await plan.getByRole('combobox', { name: 'Machine' }).selectOption(DEVICE_IDS.nas);
  }
  await activate(read);
  try {
    await expect(plan.getByRole('status')).toContainText('Reading the recipe');
  } finally {
    release();
  }
  await expect(plan.getByRole('alert')).toContainText('Synthetic read failed.');
  const retry = plan.getByRole('button', { name: 'Read again' });
  await capture(page, retry, 'plan-error');
  await activate(retry);
  await expect(plan).toContainText('is reported by other-app');
  await expect(plan).toContainText('One or more Docker bindings could not be read.');
  await expect(plan).toContainText('No recent advertisement in the Hub');
  await expect(plan).toContainText('NOT_FOUND');
  await expect(plan.getByText('Image digests').locator('+ dd')).toHaveText('None listed');
  await capture(page, plan.getByText('One or more Docker bindings could not be read.'), 'overlap');
  await activate(retry);
  await expect(plan).toContainText('Unknown · the recipe requirements could not be read.');
  await expect(plan).not.toContainText('other-app');
  await activate(retry);
  await expect(plan).toContainText('SSH is turned off.');
  await activate(retry);
  await expect(plan).toContainText('No matching Docker-published port was reported.');
}

async function copyAndHide(page: Page, activate: Activate) {
  const panel = page.getByRole('region', { name: 'Values shown once' });
  const address = panel.getByRole('link', { name: 'Open fixture' });
  await expect(address).toHaveAttribute('href', ADDRESS);
  await expect(address).toHaveAttribute('rel', 'noopener noreferrer');
  await expect(panel.getByRole('link')).toHaveCount(1);
  await page.context().route(ADDRESS, route => route.fulfill({ contentType: 'text/html', body: '<h1>Fixture only</h1>' }));
  const opened = page.waitForEvent('popup');
  await activate(address);
  const popup = await opened;
  await expect(popup.getByRole('heading', { name: 'Fixture only' })).toBeVisible();
  await popup.close();
  const group = panel.getByRole('group', { name: 'Admin password' });
  await expect(group.locator('code')).toHaveText(SAMPLE);
  await capture(page, group, 'shown');
  expect(await page.evaluate(value => {
    const live = document.querySelectorAll('[role=status],[role=alert],[aria-live]');
    return !Array.from(live).some(node => node.textContent.includes(value))
      && !Array.from(document.querySelectorAll('*')).some(node => Array.from(node.attributes).some(attr => attr.value.includes(value)));
  }, SAMPLE)).toBe(true);
  const copy = group.getByRole('button', { name: 'Copy' });
  if (page.viewportSize()?.width === 320) {
    const stacked = await group.evaluate(node => {
      const value = node.querySelector('code');
      const button = node.querySelector('button');
      return value && button && button.getBoundingClientRect().top >= value.getBoundingClientRect().bottom;
    });
    expect(stacked).toBe(true);
  }
  await activate(copy);
  await expect(group.getByRole('status')).toHaveText('Could not copy. Select the text and copy it.');
  await activate(copy);
  await expect(group.getByRole('status')).toHaveText('Copied.');
  const hide = panel.getByRole('button', { name: 'Hide' });
  await capture(page, hide, 'copied');
  const keyboard = (page.viewportSize()?.width ?? 0) >= 768;
  if (keyboard) {
    await copy.focus();
    await page.keyboard.press(test.info().project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
    await expect(hide).toBeFocused();
  }
  await activate(hide);
  await expect(panel).toHaveCount(0);
  const status = page.getByRole('region', { name: 'About OwnTracks Recorder' }).locator('#install-reason');
  await expect(status).toBeFocused({ timeout: 2500 });
  await expect(status).toBeInViewport({ ratio: 0.99 });
  if (keyboard) await expect(status).toHaveCSS('outline-style', 'solid');
  await page.screenshot({ path: test.info().outputPath('hidden.png'), animations: 'disabled', scale: 'css' });
  await expect(page.locator('body')).not.toContainText(SAMPLE);
}

async function interruptedInstall(page: Page, activate: Activate, phone: boolean, theme: string) {
  const fixture = await installFixture(page, 'interrupted');
  await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
  await page.goto('/hosting');
  await activate(page.getByRole('button', { name: 'Install from the catalogue', exact: true }));
  await activate(page.getByRole('region', { name: 'Entries' }).getByRole('button', { name: /OwnTracks Recorder/ }));
  await checkPlan(page, activate, true, fixture.release);
  const about = page.getByRole('region', { name: 'About OwnTracks Recorder' });
  const install = about.getByRole('button', { name: 'Install on nas' });
  await activate(install);
  const progress = about.locator('dl[aria-label="Install operation"]');
  const retry = about.getByRole('button', { name: 'Retry status read' });
  await expect(progress.getByText('running', { exact: true })).toBeVisible();
  await expect(retry).toBeVisible();
  if (phone) await retry.tap();
  else {
    // Tab back from the next control so the browser enters keyboard focus mode.
    const tab = test.info().project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    await retry.focus();
    await page.keyboard.press(tab);
    await expect(retry).not.toBeFocused();
    await page.keyboard.press('Shift+' + tab);
    await expect(retry).toBeFocused();
    await page.keyboard.press('Enter');
  }
  await expect.poll(() => fixture.counts().statusReads).toBe(3);
  await expect(retry).toBeEnabled();
  await expect(progress.getByText('Last observed apply state')).toBeVisible();
  await expect(progress.getByText('running', { exact: true })).toBeVisible();
  if (!phone) {
    await expect(retry).toBeFocused();
    await expect(retry).toHaveCSS('outline-style', 'solid');
    expect(await retry.evaluate(node => parseFloat(getComputedStyle(node).outlineWidth))).toBeGreaterThan(0);
  }
  await expect(install).toHaveAttribute('aria-disabled', 'true');
  await capture(page, retry, 'interrupted');
  await activate(retry);
  await expect(progress.getByText('done', { exact: true })).toBeVisible();
  await expect(progress.getByText('healthy', { exact: true })).toBeVisible();
  await expect(retry).toHaveCount(0);
  expect(fixture.counts()).toEqual({ plans: 5, writes: 1, statusReads: 4 });
}

for (const [width, theme, fixed] of [[320, 'dark', true], [390, 'light', false], [800, 'light', false],
  [1280, 'dark', false], [1280, 'light', true]] as const) {
  const phone = width < 768;
  const activate = (button: Locator) => phone ? button.tap() : button.press('Enter');
  test.describe('H288 catalogue at ' + String(width) + 'px ' + theme, () => {
    test.use({ viewport: { width, height: 844 }, hasTouch: phone });

    if (fixed) test('keep confirmed progress through two failed reads without resubmitting', async ({ page, watch }) => {
      await interruptedInstall(page, activate, phone, theme);
      expect(watch.pageErrors).toEqual([]);
    });

    test('refresh machine observations, recover an operation and hide its one-time value', async ({ page, watch }) => {
      const fixture = await installFixture(page);
      await page.addInitScript(settings => {
        localStorage.setItem('anima.theme', settings.theme);
        if (settings.width === 320) localStorage.setItem('anima.typeface.ui', 'opendyslexic');
        let refused = true;
        Object.defineProperty(navigator, 'clipboard', { value: { writeText: (text: string) => {
          if (refused) { refused = false; return Promise.reject(new Error('Synthetic denial')); }
          return text === settings.sample ? Promise.resolve() : Promise.reject(new Error('Unexpected value'));
        } } });
      }, { width, theme, sample: SAMPLE });
      await page.goto(fixed ? '/hosting' : '/hosting/catalogue');
      if (fixed) await activate(page.getByRole('button', { name: 'Install from the catalogue', exact: true }));
      const entries = page.getByRole('region', { name: 'Entries' });
      await activate(entries.getByRole('button', { name: /OwnTracks Recorder/ }));
      const about = page.getByRole('region', { name: 'About OwnTracks Recorder' });
      await expect(about).toBeVisible();
      await page.evaluate(async large => {
        if (large) document.documentElement.style.fontSize = '200%';
        await document.fonts.ready;
      }, width === 320);
      await checkPlan(page, activate, fixed, fixture.release);
      expect(fixture.counts()).toEqual({ plans: 5, writes: 0, statusReads: 0 });
      const install = about.getByRole('button', { name: 'Install on nas' });
      await activate(install);
      const retry = about.getByRole('button', { name: 'Retry status read' });
      await expect(retry).toBeVisible();
      await expect(install).toHaveAttribute('aria-disabled', 'true');
      await expect(about.getByRole('link', { name: 'Open fixture' })).toHaveCount(0);
      await capture(page, retry, 'retry');
      await activate(retry);
      await copyAndHide(page, activate);
      expect(fixture.counts()).toEqual({ plans: 5, writes: 1, statusReads: 2 });
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
