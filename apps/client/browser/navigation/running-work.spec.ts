import type { Page } from '@playwright/test';
import type { RunningWorkQuery, WorkJobState } from '../../src/lib/hub/generated/graphql';
import { DEVICE_IDS, onOperations } from '../gallery/steps';
import { expect, test } from '../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1280, height: 900 } });

const placement = 'On mac-mini <lab>';
const navigation = (page: Page) => page.getByRole('navigation', { name: 'Main', exact: true });
const running = (page: Page) => navigation(page).getByRole('region', { name: 'Running now' });
const capture = (page: Page, name: string) => page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });

function work(): RunningWorkQuery {
  const now = Date.now();
  function job(name: string, state: WorkJobState, age: number) {
    const held = state !== 'QUEUED';
    const at = new Date(now - age * 60_000).toISOString();
    return {
      id: name, repository: 'studio/' + name, type: 'build', kind: 'build', state,
      deviceId: held ? DEVICE_IDS.macMini : null, projectId: 'studio',
      createdAt: at, claimedAt: held ? at : null, placement: held ? placement : null,
    };
  }
  return {
    queued: { nodes: [job('newer', 'QUEUED', 7), job('older', 'QUEUED', 8)] },
    claimed: { nodes: [job('assets', 'CLAIMED', 1)] },
    preparing: { nodes: [job('index', 'PREPARING', 2)] },
    running: { nodes: [job('editor', 'RUNNING', 3)] },
    finishing: { nodes: [job('docs', 'FINISHING', 4)] },
  };
}

async function openWork(page: Page, theme: string) {
  await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
  const data = work();
  await onOperations(page, ['RunningWork'], route => route.fulfill({ json: { data } }));
  await page.goto('/settings#settings-appearance');
  const list = running(page);
  const links = list.getByRole('link');
  await expect(links).toHaveCount(5);
  await page.evaluate(async () => { await document.fonts.ready; });
  await expect(links).toHaveText([/^\s*docs\s*Finishing/, /^\s*editor\s*Building/, /^\s*index\s*Starting/, /^\s*assets\s*Starting/, /^\s*older\s*Waiting/]);
  await expect(list.getByText('1 more', { exact: true })).toBeVisible();
  await expect(list.getByText('newer')).toHaveCount(0);
  await expect(links.last()).toHaveAttribute('href', '/projects');
  await expect(links.last().locator('.dot')).toHaveCount(0);
  const dots = list.locator('.dot');
  await expect(dots).toHaveCount(4);
  const animations = await list.evaluate(node => Array.from(node.querySelectorAll('.dot'), dot => dot.getAnimations().length));
  expect(animations).toEqual([0, 0, 0, 0]);
  return links;
}

test('PRO-026 NAV-005: held work precedes queued projects and keyboard navigation opens its machine', async ({ page, watch, browserName }) => {
  const links = await openWork(page, 'dark');
  const editor = links.nth(1);
  await expect(editor).toHaveAttribute('href', '/devices/' + DEVICE_IDS.macMini);
  await expect(editor).toHaveAttribute('title', placement);
  const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
  await links.first().press(tab);
  await expect(editor).toBeFocused();
  await expect(editor).toHaveCSS('outline-style', 'solid');
  await expect(running(page)).toBeInViewport({ ratio: 1 });
  await capture(page, 'ordered-work');
  await navigation(page).getByRole('button', { name: 'Collapse sidebar' }).press('Enter');
  await expect(editor).toHaveAttribute('title', /^editor · Building.*\nOn mac-mini <lab>$/);
  await expect(editor).toHaveAccessibleName(/editor.*Building/);
  await links.first().press(tab);
  await expect(editor).toBeFocused();
  await expect(editor).toHaveCSS('outline-style', 'solid');
  await expect(editor).toBeInViewport({ ratio: 1 });
  await capture(page, 'compact-work');
  await page.keyboard.press('Enter');
  await expect(page.getByRole('heading', { name: 'mac-mini', level: 1 })).toBeVisible();
  await expect(navigation(page).getByRole('link', { name: 'Devices', exact: true })).toHaveAttribute('aria-current', 'page');
  expect(watch.pageErrors).toEqual([]);
});

test.describe('Work and the phone bar', () => {
  test.use({ hasTouch: true });
  test('MOB-010 PRO-052: phone destinations replace running work and touch can reopen its device after widening', async ({ page, watch }) => {
    const links = await openWork(page, 'light');
    const nav = navigation(page);
    const live = nav.getByRole('button', { name: 'Live sessions, 5', exact: true });
    await live.tap();
    const sessions = page.getByRole('group', { name: 'Live sessions' });
    await expect(sessions).toBeVisible();
    await expect(sessions.getByRole('button', { name: /^Stop session on / })).toHaveCount(5);
    await capture(page, 'sessions-beside-work');
    await page.setViewportSize({ width: 390, height: 844 });
    await expect(sessions).toHaveCount(0);
    await expect(live).toHaveCount(0);
    await expect(running(page)).toHaveCount(0);
    await expect(nav.getByRole('link')).toHaveCount(5);
    await nav.getByRole('link', { name: 'Hosting' }).tap();
    await expect(page.getByRole('combobox', { name: 'Hosting section' })).toBeVisible();
    await expect(nav.getByRole('link', { name: 'Hosting' })).toHaveAttribute('aria-current', 'page');
    await capture(page, 'phone-destinations');
    await page.setViewportSize({ width: 1280, height: 900 });
    await expect(links).toHaveCount(5);
    await expect(sessions).toHaveCount(0);
    const editor = links.nth(1);
    await expect(editor).toBeInViewport({ ratio: 1 });
    await editor.tap();
    await expect(page.getByRole('heading', { name: 'mac-mini', level: 1 })).toBeVisible();
    expect(watch.pageErrors).toEqual([]);
  });
});
