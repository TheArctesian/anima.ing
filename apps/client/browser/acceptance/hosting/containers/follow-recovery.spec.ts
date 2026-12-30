import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { expect, test } from '../../../test-hub';
import { DEVICE_IDS } from '../../screens';

const disposable = process.env['VITE_ANIMA_DISPOSABLE_FOLLOW'] === '1';
const followId = '36d7a8ef-1664-4f46-bd24-53ef37e5ba9a';
const cursor = 'synthetic-next-page';
const snapshot = 'Snapshot · up to 200 lines · received';

interface Start {
  deviceId: string;
  containerId: string;
  requestId: string;
  tail: number;
}

async function interceptFollow(page: Page) {
  let release!: () => void;
  const reviewed = new Promise<void>(resolve => { release = resolve; });
  const starts: Start[] = [];
  const statuses: unknown[] = [];
  const reads: unknown[] = [];
  const stops: unknown[] = [];
  const receipt = (state: string) => ({
    deviceId: DEVICE_IDS.gpuBox, containerId: starts[0]?.containerId, followId,
    state, reason: null, expiresAt: '2099-12-12T07:00:00Z',
  });
  await onOperations(page, ['StartContainerFollow'], route => {
    starts.push((route.request().postDataJSON() as { variables: Start }).variables);
    return route.fulfill({ json: {
      data: null, errors: [{ message: 'Start reply unavailable.', extensions: { code: 'INTERNAL' } }],
    } });
  });
  await onOperations(page, ['ContainerFollowStatus'], route => {
    statuses.push((route.request().postDataJSON() as { variables: unknown }).variables);
    return route.fulfill({ json: { data: { containerFollowStatus: receipt('PENDING') } } });
  });
  await onOperations(page, ['ContainerFollowPage'], async route => {
    reads.push((route.request().postDataJSON() as { variables: unknown }).variables);
    const first = reads.length === 1;
    // Keep the valid page visible until it has been checked, then change the scope.
    if (!first) await reviewed;
    const pageContainerFollow = first ? {
      receipt: receipt('FOLLOWING'),
      entries: [
        { sequence: '21', text: 'Model ready', cut: false },
        { sequence: '22', text: 'Loading context', cut: true },
      ],
      gap: { reason: 'RETENTION', earliestSequence: '21' }, nextCursor: cursor,
    } : {
      receipt: { ...receipt('FOLLOWING'), containerId: 'f'.repeat(64) },
      entries: [{ sequence: '23', text: 'Unrelated container output', cut: false }],
      gap: null, nextCursor: null,
    };
    await route.fulfill({ json: { data: { pageContainerFollow } } });
  });
  await onOperations(page, ['StopContainerFollow'], route => {
    stops.push((route.request().postDataJSON() as { variables: unknown }).variables);
    return route.fulfill({ json: { data: { stopContainerFollow: { followId, state: 'ENDED', reason: 'STOPPED' } } } });
  });
  return { starts, statuses, reads, stops, release };
}

async function reveal(target: Locator) {
  await target.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect.poll(() => target.evaluate(node => {
    const box = node.getBoundingClientRect();
    return node.contains(document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2));
  })).toBe(true);
}

async function capture(target: Locator, name: string) {
  await reveal(target);
  expect(await target.evaluate(node => node.scrollWidth <= node.clientWidth && document.documentElement.scrollWidth <= innerWidth)).toBe(true);
  await target.page().screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function openLog(page: Page, phone: boolean) {
  await page.goto('/hosting');
  const containers = page.getByRole('radio', { name: 'Containers', exact: true });
  if (phone) await containers.tap();
  else await containers.press('Space');
  await expect(containers).toBeChecked();
  const select = page.getByRole('button', { name: 'ollama on gpu-box', exact: true });
  if (phone) await select.tap();
  else await select.click();
  await expect(select).toHaveAttribute('aria-expanded', 'true');
  const table = page.getByRole('table', { name: 'Details for ollama on gpu-box', exact: true });
  const log = table.getByRole('button', { name: 'Log of ollama', exact: true });
  await reveal(log);
  if (phone) await log.tap();
  else await log.press('Enter');
  const pane = page.getByRole('region', { name: 'Log of ollama', exact: true });
  await expect(pane.getByText(snapshot)).toBeVisible();
  await expect(pane.getByRole('listitem')).toHaveCount(12);
  await page.evaluate(() => document.fonts.ready);
  return pane;
}

async function expectFollowTarget(button: Locator, phone: boolean) {
  if (phone) {
    await expect.poll(() => button.evaluate(node => {
      const box = node.getBoundingClientRect();
      return Math.min(box.width, box.height);
    })).toBeGreaterThanOrEqual(44);
    return;
  }
  await expect(button).toBeFocused();
  await expect(button).toHaveCSS('outline-style', 'solid');
  await expect(button).toBeInViewport({ ratio: 1 });
}

async function startFollowing(button: Locator, phone: boolean) {
  await reveal(button);
  if (phone) {
    await expectFollowTarget(button, phone);
    return button.tap();
  }
  const tab = test.info().project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
  await button.press(tab);
  await button.page().keyboard.press('Shift+' + tab);
  await expect(button).toBeFocused();
  await expect(button).toHaveCSS('outline-style', 'solid');
  await button.page().keyboard.press('Enter');
}

async function recover(pane: Locator, follow: Locator, phone: boolean, calls: Awaited<ReturnType<typeof interceptFollow>>) {
  const start = follow.getByRole('button', { name: 'Follow live' });
  try {
    await startFollowing(start, phone);
    await expect(follow.getByRole('status')).toHaveText(['Following live', 'Some earlier lines have expired.']);
    await expect(pane.getByText(snapshot)).toHaveCount(0);
    await expect(pane.getByRole('button', { name: 'Refresh' })).toHaveCount(0);
    const list = follow.getByRole('list', { name: 'Live log lines, oldest first' });
    await expect(list).toHaveAttribute('tabindex', '0');
    await expect(list.getByRole('listitem')).toHaveText(['Model ready', /Loading context\s*Line cut/u]);
    await expectFollowTarget(follow.getByRole('button', { name: 'Stop follow' }), phone);
    await capture(follow, 'retention');
    await expect(follow.getByRole('button', { name: 'Stop follow' })).toBeInViewport({ ratio: 1 });
  } finally {
    calls.release();
  }
  await expect(follow.getByRole('status')).toHaveText(['The follow is unavailable.'], { timeout: 10_000 });
  await expect(follow.getByRole('listitem')).toHaveCount(0);
  await expect(pane.getByText('Unrelated container output')).toHaveCount(0);
  await expect(start).toBeEnabled();
  await expect(pane.getByText(snapshot)).toBeVisible();
  await expect(pane.getByRole('listitem')).toHaveCount(12);
  await expectFollowTarget(start, phone);
  await capture(follow, 'snapshot-restored');
  await expect.poll(() => calls.stops).toEqual([{ followId }]);
  expect(calls.starts).toHaveLength(1);
  expect(calls.starts[0]).toMatchObject({ deviceId: DEVICE_IDS.gpuBox, tail: 200 });
  expect(calls.starts[0]?.containerId).toMatch(/^[a-f0-9]{64}$/u);
  expect(calls.starts[0]?.requestId).toMatch(/^[a-f0-9-]{36}$/u);
  expect(calls.statuses).toEqual([{ requestId: calls.starts[0]?.requestId }]);
  expect(calls.reads).toEqual([{ followId, after: null }, { followId, after: cursor }]);
}

for (const width of [390, 1440]) {
  const phone = width === 390;
  const theme = phone ? 'dark' : 'light';
  test.describe('container log ' + width, () => {
    test.use({ signedIn: true, viewport: { width, height: 900 }, hasTouch: phone, reducedMotion: 'reduce', colorScheme: theme });
    const scenario = disposable ? 'follow recovers one start and rejects a changed container' : 'snapshot filters without live controls';
    test(scenario, async ({ page, hub, watch }) => {
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      const calls = await interceptFollow(page);
      const pane = await openLog(page, phone);
      const follow = pane.getByRole('region', { name: 'Live container follow' });
      if (disposable) await recover(pane, follow, phone, calls);
      else {
        await expect(follow).toHaveCount(0);
        const warning = pane.getByRole('radio', { name: 'Warning' });
        await reveal(warning);
        if (phone) await warning.tap();
        else await warning.press('Space');
        await expect(warning).toBeChecked();
        await expect(pane.getByRole('listitem')).toHaveCount(3);
        await capture(warning, 'snapshot-warning');
        expect([...calls.starts, ...calls.statuses, ...calls.reads, ...calls.stops]).toEqual([]);
      }
      expect(hub.recording.where({ operation: 'ContainerLog' })).toHaveLength(1);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
