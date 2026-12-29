import type { Locator, Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import { expect, test } from '../../test-hub';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';

test.use({ signedIn: true, viewport: { width: 1440, height: 900 }, reducedMotion: 'reduce' });

function release(version: string, day: string, states: string[], versionLabel = version) {
  const createdAt = '2026-11-' + day + 'T12:00:00Z';
  const jobs = states.map((state, i) => ({
    id: version + String(i), releaseId: version, state, attempts: 1,
    target: ['LINUX_X86_64', 'DARWIN_UNIVERSAL', 'WINDOWS_X86_64'][i],
    builderName: null, failureReason: null, stateChangedAt: createdAt, queuedAt: createdAt,
    claimedAt: null, buildingAt: null, uploadingAt: null, publishedAt: null, failedAt: null, cancelledAt: null,
  }));
  return { node: { id: version, version: versionLabel, commit: 'bd08a6197f29602a120b2879d965bc8f17a115a1', createdBy: 'owner', createdAt, jobs } };
}

async function mockReleases(page: Page) {
  const results: Record<string, unknown> = {
    Releases: { releases: { edges: [
      release('1.3.0', '12', ['PUBLISHED', 'UPLOADING', 'BUILDING']),
      release('1.2.9', '11', ['PUBLISHED', 'FAILED', 'CANCELLED']),
      release('1.2.8', '10', ['QUEUED', 'CLAIMED']),
      release('1.2.7', '09', []),
      release('prior', '08', ['FAILED'], '1.2.8'),
      release('retry', '07', ['FAILED'], '1.2.7'),
      release('1.2.6', '06', ['PUBLISHED']),
    ] } },
    NextReleaseVersion: { nextReleaseVersion: '1.3.1' },
    Builders: { builders: [] },
    BuildJobLog: { buildJobLog: [] },
  };
  await page.route('**/graphql', async route => {
    const body = route.request().postDataJSON() as { query: string };
    const name = getOperationAST(parse(body.query))?.name?.value ?? '';
    if (!Object.hasOwn(results, name)) return route.fallback();
    return route.fulfill({ json: { data: results[name] } });
  });
}

async function checkFoldedAttempt(page: Page) {
  const earlier = page.getByRole('button', { name: /1\.2\.8.*Failed/ });
  await earlier.focus();
  await page.setViewportSize({ width: 1280, height: 900 });
  const disclosure = page.getByRole('button', { name: '1 earlier attempt at 1.2.8' });
  await expect(disclosure).toBeFocused();
  await expect(disclosure).toHaveAttribute('aria-expanded', 'false');
  await disclosure.press('Enter');
  await expect(page.getByRole('article', { name: 'Release 1.2.8, attempt 1' })).toBeVisible();
}

async function checkJobFocus(page: Page) {
  const card = page.getByRole('article', { name: 'Release 1.2.9' });
  const unselected = card.getByRole('button', { name: /Show log of linux/ });
  await page.setViewportSize({ width: 2100, height: 1100 });
  await expect(page.getByRole('navigation', { name: 'Choose a release' })).toBeVisible();
  await unselected.focus();
  await page.setViewportSize({ width: 1280, height: 900 });
  const folded = page.getByRole('button', { name: '1 earlier attempt at 1.2.7' });
  await expect(folded).toBeVisible();
  await expect(unselected).toBeFocused();
  await expect(unselected).toHaveAttribute('aria-pressed', 'false');
  await page.setViewportSize({ width: 2100, height: 1100 });
  await expect(folded).toBeHidden();
  await expect(unselected).toBeFocused();
  await page.setViewportSize({ width: 1280, height: 900 });
  await folded.focus();
  await page.setViewportSize({ width: 2100, height: 1100 });
  await expect(page.getByRole('button', { name: /1\.2\.7.*Failed/ })).toBeFocused();
  await expect(page.getByRole('heading', { name: 'Log: darwin-universal' })).toBeVisible();
}

async function checkContrast(nav: Locator) {
  const failures = await nav.locator('button:enabled').evaluateAll(buttons => {
    const ctx = document.createElement('canvas').getContext('2d');
    if (!ctx) throw new Error('Canvas unavailable for release contrast check');
    const paint = (color: string) => {
      ctx.fillStyle = color;
      ctx.fillRect(0, 0, 1, 1);
      const [r, g, b] = Array.from(ctx.getImageData(0, 0, 1, 1).data, byte => {
        const c = byte / 255;
        return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
      });
      if (r === undefined || g === undefined || b === undefined) throw new Error('Missing RGB sample');
      return 0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05;
    };
    const issues: string[] = [];
    for (const button of buttons) {
      for (const label of button.querySelectorAll('strong, code, .summary > span, .target > span')) {
        const layers = [];
        for (let el: Element | null = label; el; el = el.parentElement) layers.push(getComputedStyle(el).backgroundColor);
        let bg = paint('white');
        for (const color of layers.reverse()) bg = paint(color);
        const fg = paint(getComputedStyle(label).color);
        const ratio = Math.max(bg, fg) / Math.min(bg, fg);
        if (ratio < 4.5) issues.push(label.textContent + ' ' + ratio.toFixed(2));
      }
    }
    return issues;
  });
  expect(failures).toEqual([]);
}

async function checkPublished(nav: Locator) {
  const published = nav.getByRole('button', { name: /1[.]2[.]6 Published/ });
  await published.press('Enter');
  await expect(published).toHaveAttribute('aria-current', 'true');
  await checkContrast(nav);
}

for (const theme of ['dark', 'light']) {
  test('DS-09: release targets have readable states and keyboard selection in ' + theme, async ({ context, page, watch }) => {
    await installDesktopShell(context, EVERY_STATE);
    await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
    await mockReleases(page);
    await page.goto('/builds');
    const nav = page.getByRole('navigation', { name: 'Choose a release' });
    await expect(nav).toBeVisible();
    await page.evaluate(() => document.fonts.ready);
    await page.setViewportSize({ width: 1440, height: 1100 });
    await nav.screenshot({ path: test.info().outputPath('releases.png'), scale: 'css', animations: 'disabled' });
    await page.setViewportSize({ width: 1440, height: 900 });
    const current = nav.getByRole('button', { name: /1\.3\.0/ });
    await expect(current).toHaveAccessibleName(/Linux Published.*macOS Uploading.*Windows Building/);
    const failed = nav.getByRole('button', { name: /1\.2\.9/ });
    await expect(failed).toHaveAccessibleName(/macOS Failed.*Windows Cancelled/);
    await expect(nav.getByRole('button', { name: /1\.2\.8.*Queued/ })).toHaveAccessibleName(/Linux Queued.*macOS Claimed/);
    await expect(nav.getByRole('button', { name: /1\.2\.7.*No jobs/ })).toBeDisabled();
    await expect(nav.getByRole('button', { name: /1\.2\.7.*No jobs/ })).toHaveAccessibleName(/No jobs/, { timeout: 1500 });
    const fallback = nav.getByRole('button', { name: /1\.2\.8.*Queued/ });
    await checkPublished(nav);
    await fallback.press('Enter');
    await expect(fallback).toHaveAttribute('aria-current', 'true');
    await expect(page.getByRole('heading', { name: 'Log: linux-x86_64' })).toBeVisible();
    await current.press('Enter');
    await expect(current).toHaveAttribute('aria-current', 'true');
    await checkContrast(nav);
    await expect(page.getByRole('heading', { name: 'Log: windows-x86_64' })).toBeVisible();
    await failed.press('Enter');
    await expect(failed).toHaveAttribute('aria-current', 'true');
    await checkContrast(nav);
    await expect(failed).toBeFocused();
    await expect(page.getByText('Log: darwin-universal', { exact: false })).toBeVisible();
    await expect.poll(() => nav.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
    await page.setViewportSize({ width: 2100, height: 1100 });
    await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    await expect.poll(() => nav.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
    await failed.screenshot({ path: test.info().outputPath('selected.png'), scale: 'css', animations: 'disabled' });
    await expect(failed).toBeFocused();
    await page.setViewportSize({ width: 1280, height: 900 });
    const card = page.getByRole('article', { name: 'Release 1.2.9' });
    await expect(card).toBeVisible();
    await expect(nav).toBeHidden();
    await expect(page.getByRole('heading', { name: 'Log: darwin-universal' })).toBeVisible();
    await expect.poll(() => card.evaluate(node => node.scrollWidth <= node.clientWidth + 1)).toBe(true);
    await expect(card.getByRole('button', { name: /Show log of darwin-universal/ })).toBeFocused();
    const other = page.getByRole('article', { name: 'Release 1.2.8' });
    await other.getByRole('button', { name: /Show log of linux/ }).focus();
    await page.setViewportSize({ width: 2100, height: 1100 });
    await expect(fallback).toBeFocused();
    await expect(failed).toHaveAttribute('aria-current', 'true');
    await page.setViewportSize({ width: 1280, height: 900 });
    await expect(other.getByRole('button', { name: /Show log of linux/ })).toBeFocused();
    await expect(page.getByRole('heading', { name: 'Log: darwin-universal' })).toBeVisible();
    await expect(page.getByRole('article', { name: 'Release 1.2.7' })).toContainText('No jobs');
    await page.setViewportSize({ width: 2100, height: 1100 });
    await checkFoldedAttempt(page);
    await checkJobFocus(page);
    expect(watch.pageErrors).toEqual([]);
  });
}
