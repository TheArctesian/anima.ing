import type { Locator, Page } from '@playwright/test';
import { getOperationAST, graphql, parse } from 'graphql';
import { expect, test } from '../../../test-hub';
import { loadFixtures } from '../../../synthetic/fixtures';
import { fieldFromFixtures, loadSchema } from '../../../synthetic/graphql/graphql-schema';
import { allDevices, connection, newHubState } from '../../../synthetic/model';
import { DEVICE_IDS } from '../../screens';

test.use({ signedIn: true, reducedMotion: 'reduce', hasTouch: true });

function gate() {
  let release!: () => void;
  const waiting = new Promise<void>(resolve => { release = resolve; });
  return { waiting, release };
}

// The shared synthetic hub paginates every device. Apply the name filter here only.
async function matchingDevices(query: string, name: string) {
  const devices = allDevices(newHubState(loadFixtures(), () => new Date()));
  return graphql({
    schema: loadSchema(), source: query, variableValues: { filter: { name } },
    fieldResolver: fieldFromFixtures,
    rootValue: { devices: connection(devices.filter(device => String(device.name).includes(name))) },
  });
}

async function historyFixture(page: Page) {
  const list = gate();
  const detail = gate();
  const reads: (string | null)[] = [];
  const state = { retry: false, unavailable: false, empty: false };
  const row = {
    id: 'build-1', deviceId: DEVICE_IDS.gpuBox, type: 'Build', attempt: 1,
    changedAt: '2026-12-21T12:00:00Z', endedAt: null,
  };
  await page.route('**/graphql', async route => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: { id: string; after: string | null; filter?: { name?: string } } };
    const operation = getOperationAST(parse(query))?.name?.value;
    if (operation === 'Devices' && variables.filter?.name) {
      return route.fulfill({ json: await matchingDevices(query, variables.filter.name) });
    }
    if (operation === 'PhoneFailedJobs') {
      reads.push(variables.after);
      await list.waiting;
      if (state.unavailable) return route.fulfill({ json: { errors: [{ message: 'History unavailable' }] } });
      const older = variables.after === 'earlier';
      const hasNextPage = !older && !state.empty;
      const jobs = {
        nodes: state.empty ? [] : [older ? { ...row, id: 'build-0', deviceId: null } : row],
        pageInfo: { hasNextPage, endCursor: hasNextPage ? 'earlier' : null },
      };
      return route.fulfill({ json: { data: { jobs } } });
    }
    if (operation === 'PhoneFailedJob') {
      await detail.waiting;
      const job = {
        ...row, state: 'FAILED', attempt: state.retry ? 2 : 1,
        reason: 'Worker stopped', repository: 'example/a-long-repository-name-for-the-compact-device-list',
      };
      return route.fulfill({ json: { data: { job: { job: variables.id === row.id ? job : null } } } });
    }
    return route.fallback();
  });
  return { reads, list, detail, state };
}

async function reachable(button: Locator) {
  const nav = button.page().getByRole('navigation', { name: 'Main', exact: true });
  await expect(button).toBeFocused();
  await expect.poll(async () => {
    const [target, bar] = await Promise.all([button.boundingBox(), nav.boundingBox()]);
    return target && bar && target.height >= 44 && target.y >= 0 && target.y + target.height <= bar.y;
  }).toBe(true);
}

async function inspectAttempt(page: Page, fixture: Awaited<ReturnType<typeof historyFixture>>) {
  const history = page.locator('details.history');
  const first = history.getByRole('button', { name: /gpu-box · Build/ });
  await expect(first).toHaveAttribute('aria-expanded', 'false');
  await page.keyboard.press('Tab');
  await reachable(first);
  await page.screenshot({ path: test.info().outputPath('focus.png'), scale: 'css' });
  await page.keyboard.press('Enter');
  try {
    await expect(history.getByText('Checking this attempt…')).toBeVisible();
  } finally {
    fixture.detail.release();
  }
  await expect(first).toHaveAttribute('aria-expanded', 'true');
  await expect(history.getByText('Worker stopped')).toBeVisible();
  await expect(history.getByText(/Attempt 1$/)).toBeVisible();
  expect(await history.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
  await history.getByText('Worker stopped').scrollIntoViewIfNeeded();
  await page.screenshot({ path: test.info().outputPath('detail.png'), scale: 'css' });
  await first.tap();
  await expect(history.getByText('Worker stopped')).toHaveCount(0);
  fixture.state.retry = true;
  await first.tap();
  await expect(history.getByText(/no longer available/)).toBeVisible();
  await expect(history.getByText('Worker stopped')).toHaveCount(0);
}

for (const [width, height] of [[320, 568], [390, 844], [600, 390]] as const) {
  test(`MOB-015 M2-18: search and navigate failed attempts at ${width}px`, async ({ page, watch }) => {
    await page.setViewportSize({ width, height });
    await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 390 ? 'light' : 'dark');
    const fixture = await historyFixture(page);
    await page.goto('/devices');
    const search = page.getByRole('searchbox', { name: 'Search by name' });
    await expect(page.getByRole('link', { name: /gpu-box/ })).toBeVisible();
    if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    await search.fill('gpu-box');
    await expect(page).toHaveURL(url => url.searchParams.get('q') === 'gpu-box');
    await expect(page.getByRole('list', { name: 'Devices' }).getByRole('listitem')).toHaveCount(1);
    await expect(page.getByRole('button', { name: 'SSH to gpu-box' })).toBeVisible();
    await expect(search).toBeFocused();
    await page.screenshot({ path: test.info().outputPath('search.png'), scale: 'css' });
    await page.keyboard.press('Tab');
    await reachable(page.getByRole('button', { name: 'Add device', exact: true }));
    const history = page.locator('details.history');
    const summary = history.locator('summary');
    await expect(summary).toBeVisible();
    expect(fixture.reads).toEqual([]);
    await summary.press('Enter');
    try {
      await expect(history.getByText('Checking failed jobs…')).toBeVisible();
    } finally {
      fixture.list.release();
    }
    await inspectAttempt(page, fixture);
    await history.getByRole('button', { name: /gpu-box/ }).focus();
    await page.keyboard.press('Tab');
    await reachable(history.getByRole('button', { name: 'Older jobs' }));
    await page.keyboard.press('Enter');
    const unassigned = history.getByRole('button', { name: /Unassigned/ });
    await expect(unassigned).toBeVisible();
    await unassigned.press('Tab');
    await reachable(history.getByRole('button', { name: 'Latest jobs' }));
    await page.keyboard.press('Enter');
    await expect(history.getByRole('button', { name: /gpu-box/ })).toHaveAttribute('aria-expanded', 'false');
    expect(fixture.reads).toEqual([null, 'earlier', null]);
    fixture.state.unavailable = true;
    await history.getByRole('button', { name: 'Older jobs' }).tap();
    await expect(history.getByText('Failed jobs unavailable')).toBeVisible();
    await history.getByText('Failed jobs unavailable').evaluate(el => el.scrollIntoView({ block: 'center' }));
    await page.screenshot({ path: test.info().outputPath('unavailable.png'), scale: 'css' });
    fixture.state.unavailable = false;
    fixture.state.empty = true;
    await history.getByRole('button', { name: 'Latest jobs' }).tap();
    await expect(history.getByText('No failed jobs')).toBeVisible();
    await expect(search).toHaveValue('gpu-box');
    expect(watch.pageErrors).toEqual([]);
  });
}

for (const width of [320, 390]) {
  test(`M2-18: recover unavailable history after closing Add device at ${width}px`, async ({ page, watch }, info) => {
    await page.setViewportSize({ width, height: width === 320 ? 568 : 844 });
    await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), width === 320 ? 'dark' : 'light');
    const fixture = await historyFixture(page);
    fixture.state.unavailable = true;
    fixture.list.release();
    await page.goto('/devices');
    const search = page.getByRole('searchbox', { name: 'Search by name' });
    await search.fill('gpu-box');
    await expect(page.getByRole('list', { name: 'Devices' }).getByRole('listitem')).toHaveCount(1);
    if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    const add = page.getByRole('button', { name: 'Add device', exact: true });
    await add.focus();
    await add.tap();
    const dialog = page.getByRole('dialog', { name: 'Add device' });
    await expect(dialog).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(dialog).toHaveCount(0);
    await expect(add).toBeFocused();
    await expect(search).toHaveValue('gpu-box');
    const ssh = page.getByRole('button', { name: 'SSH to gpu-box' });
    await expect(ssh).toHaveText('');
    await expect(ssh.locator('svg')).toBeVisible();
    const history = page.locator('details.history');
    const summary = history.locator('summary');
    expect(fixture.reads).toEqual([]);
    expect(await summary.evaluate(node => node.getBoundingClientRect().top)).toBeGreaterThanOrEqual(
      await ssh.evaluate(node => node.getBoundingClientRect().bottom),
    );
    await summary.tap();
    await expect(history.getByRole('status')).toHaveText('Failed jobs unavailable');
    await history.evaluate(node => node.scrollIntoView({ block: 'center' }));
    await page.screenshot({ path: info.outputPath('unavailable-first.png'), scale: 'css', animations: 'disabled' });
    const reload = history.getByRole('button', { name: 'Reload history' });
    await expect(reload).toHaveAccessibleDescription('Failed jobs unavailable', { timeout: 2000 });
    await expect(reload).toBeInViewport({ ratio: 0.99 });
    expect(await reload.evaluate(node => {
      const box = node.getBoundingClientRect();
      return box.height >= 44 && node.contains(document.elementFromPoint(box.x + box.width / 2, box.bottom - 2));
    })).toBe(true);
    fixture.state.unavailable = false;
    if (width === 320) await reload.tap();
    else await reload.press('Enter');
    await expect(summary).toBeFocused();
    await expect(history.getByRole('button', { name: /gpu-box · Build/ })).toBeVisible();
    await expect(reload).toHaveCount(0);
    await page.screenshot({ path: info.outputPath('restored.png'), scale: 'css', animations: 'disabled' });
    await summary.press('Enter');
    await expect(history).not.toHaveAttribute('open');
    await expect(search).toHaveValue('gpu-box');
    await expect(page).toHaveURL(url => url.searchParams.get('q') === 'gpu-box');
    expect(fixture.reads).toEqual([null, null]);
    expect(watch.pageErrors).toEqual([]);
  });
}
