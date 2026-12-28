import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installCodeAnswers } from '../../../gallery/code-phone/answers';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../gallery/code-phone/phone-frame';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';

const address = HUB_ORIGIN + '/graphql';
const prompt = 'Keep my draft while checking the lab';
const unavailable = { data: null, errors: [{ message: 'The relay is unavailable.', extensions: { code: 'UNAVAILABLE' } }] };
test.use({ signedIn: true, hasTouch: true, reducedMotion: 'reduce' });
test.beforeEach(async ({ context }) => {
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
});

async function capture(page: Page, target: Locator, name: string) {
  await target.evaluate(node => node.scrollIntoView({ block: 'center' }));
  await expect.poll(() => target.evaluate(node => {
    const box = node.getBoundingClientRect();
    const x = box.left + box.width / 2;
    // Firefox can report visible overflow for a scrolling textarea. Verify its actual scroll range.
    if (node instanceof HTMLTextAreaElement) node.scrollTop = node.scrollHeight;
    return node.scrollWidth <= node.clientWidth + 1 && node.scrollHeight <= node.clientHeight + node.scrollTop + 1
      && [box.top + 1, box.bottom - 1].every(y => node.contains(document.elementFromPoint(x, y)));
  })).toBe(true);
  await expectPhoneFrame(page);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function launchActions(page: Page) {
  const agent = page.getByRole('button', { name: 'Choose agent and access' });
  const start = page.getByRole('button', { name: 'Start thread' });
  const a = await agent.boundingBox(), b = await start.boundingBox();
  if (!a || !b) throw new Error('Launch controls missing');
  expect(a.x + a.width <= b.x || a.y + a.height <= b.y || b.x + b.width <= a.x || b.y + b.height <= a.y,
    'The agent selector and start action must not overlap').toBe(true);
  await capture(page, agent, 'choose-agent');
}

async function draft(page: Page, scale: number) {
  await page.goto('/code');
  await page.getByRole('button', { name: 'New thread', exact: true }).tap();
  const field = page.getByLabel('First prompt');
  await field.fill(prompt);
  await page.evaluate(async size => {
    document.documentElement.style.fontSize = String(size) + '%';
    await document.fonts.ready;
  }, scale);
  return field;
}

test.describe('Android offline computer recovery', () => {
  test.use({ userAgent: ANDROID, viewport: { width: 320, height: 568 } });
  test('a refused wake and failed target refresh preserve the new thread draft', async ({ page, watch }) => {
    const wakes: string[] = [];
    let ready = false;
    let starts = 0;
    await page.route(address, async route => {
      const { query, variables } = route.request().postDataJSON() as { query: string; variables: { deviceId: string } };
      if (query.includes('CodeInboxNodes')) {
        const node = { id: 'dev-4', name: 'lab', status: ready ? 'UP' : 'DOWN', os: 'WINDOWS', metricsSource: 'DAEMON', macAddress: '02:00:00:00:00:04' };
        const devices = { edges: [{ node }], pageInfo: { hasNextPage: false, endCursor: null } };
        return route.fulfill({ json: { data: { devices } } });
      }
      if (query.includes('WakeDevice')) {
        wakes.push(variables.deviceId);
        return route.fulfill({ json: unavailable });
      }
      if (query.includes('agentThreadStartTargets') && wakes.length && !ready) return route.fulfill({ json: unavailable });
      if (query.includes('MobileRemoteStart')) starts++;
      return route.fallback();
    });
    const field = await draft(page, 200);
    const offline = page.locator('summary').filter({ hasText: 'Offline computers' });
    await offline.tap();
    const wake = page.getByRole('button', { name: 'Wake lab' });
    await wake.tap();
    const message = page.locator('details').getByText('The relay is unavailable.');
    await expect(message).toBeVisible();
    await capture(page, message, 'wake-refused');
    await expect(wake).toBeEnabled();
    const refresh = page.getByRole('button', { name: 'Refresh computers' });
    const wakeBottom = await wake.evaluate(button => button.getBoundingClientRect().bottom);
    expect(await refresh.evaluate(button => button.getBoundingClientRect().top)).toBeGreaterThan(wakeBottom);
    await refresh.tap();
    const retry = page.getByRole('button', { name: 'Refresh list', exact: true });
    await expect(retry).toBeEnabled();
    await expect(field).toHaveValue(prompt);
    await capture(page, retry, 'refresh-list');
    ready = true;
    await retry.tap();
    await expect(offline).toHaveCount(0);
    await expect(retry).toHaveCount(0);
    await expect(field).toHaveValue(prompt);
    await launchActions(page);
    await capture(page, field, 'recovered');
    await field.tap();
    await expect(field).toBeFocused();
    await field.evaluate((node, end) => (node as HTMLTextAreaElement).setSelectionRange(end, end), prompt.length);
    await page.keyboard.insertText(' again');
    await expect(field).toHaveValue(prompt + ' again');
    expect(wakes).toEqual(['dev-4']);
    expect(starts).toBe(0);
    expect(watch.pageErrors).toEqual([]);
  });
});

test.describe('iPhone first prompt recovery', () => {
  test.use({ userAgent: IPHONE, viewport: { width: 390, height: 844 } });
  test('a missing first prompt receipt can be checked without starting again', async ({ page, watch }) => {
    const starts: string[] = [], reads: string[] = [];
    let recovered = false;
    await page.route(address, async route => {
      const { query, variables } = route.request().postDataJSON() as { query: string; variables: { input: { launch: string }; command: string } };
      if (query.includes('MobileRemoteStart')) {
        starts.push(variables.input.launch);
        const startAgentThread = { launch: variables.input.launch, state: 'started', binding: 'bound', thread: 'attention', firstCommand: 'first' };
        return route.fulfill({ json: { data: { startAgentThread } } });
      }
      if (query.includes('MobileRemoteCommand')) {
        reads.push(variables.command);
        const agentThreadCommand = { command: variables.command, state: 'refused', cause: 'device_offline' };
        return route.fulfill({ json: recovered ? { data: { agentThreadCommand } } : unavailable });
      }
      return route.fallback();
    });
    await page.goto('/code');
    await page.getByRole('button', { name: 'New project' }).tap();
    await page.getByLabel('Project name').fill('Clock');
    await page.getByLabel('First prompt').fill(prompt);
    await page.getByRole('button', { name: 'Start thread' }).tap();
    await expect(page.getByText('Thread started on the computer.')).toBeVisible();
    await expect.poll(() => reads.length).toBeGreaterThan(0);
    const retry = page.getByRole('button', { name: 'Check first prompt' });
    await expect(page.getByText('The hub could not confirm whether the first prompt arrived.')).toBeVisible();
    await expect(retry).toBeEnabled();
    await capture(page, retry, 'receipt-unavailable');
    recovered = true;
    await retry.tap();
    const refusal = page.getByText('First prompt · The computer or hub refused the action. The computer is offline.');
    await expect(refusal).toBeVisible({ timeout: 3000 });
    await expect(retry).toHaveCount(0);
    await capture(page, refusal, 'receipt-refused');
    await expect(page.getByRole('link', { name: 'Open thread' })).toHaveAttribute('href', '/code?thread=attention');
    expect(starts).toHaveLength(1);
    expect(new Set(reads)).toEqual(new Set(['first']));
    expect(watch.pageErrors).toEqual([]);
  });
});

async function delayedWake(page: Page) {
  const state = { online: false, reads: 0, wakes: [] as string[], starts: 0 };
  await page.route(address, async route => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: { deviceId: string } };
    if (query.includes('CodeInboxNodes')) {
      const devices = [
        { id: 'dev-4', name: 'spare', status: 'DOWN', os: 'WINDOWS', metricsSource: 'DAEMON' },
        { id: 'dev-2', name: 'build-box', status: state.online ? 'UP' : 'DOWN', os: 'WINDOWS', metricsSource: 'DAEMON', macAddress: '02:00:00:00:00:02' },
      ];
      const edges = devices.map(node => ({ node }));
      return route.fulfill({ json: { data: { devices: { edges, pageInfo: { hasNextPage: false, endCursor: null } } } } });
    }
    if (query.includes('WakeDevice')) {
      state.wakes.push(variables.deviceId);
      const wakeDevice = { route: 'LINK_DEVICE', sentAt: new Date().toISOString(), relayName: 'relay' };
      return route.fulfill({ json: { data: { wakeDevice } } });
    }
    if (query.includes('MobileRemoteTargets')) {
      state.reads++;
      if (state.online) return route.fallback();
      const active = { device: 'dev-1', project: 'github.com/acme/anima', folder: '/Users/you/anima', program: 'claude_code',
        expiresAt: new Date(Date.now() + 3_600_000).toISOString() };
      return route.fulfill({ json: { data: { agentThreadStartTargets: [active] } } });
    }
    if (query.includes('MobileRemoteStart')) state.starts++;
    return route.fallback();
  });
  return state;
}

test.describe('iPhone delayed computer recovery', () => {
  test.use({ userAgent: IPHONE, viewport: { width: 320, height: 568 } });
  test('a late computer after wake timeout can be selected without losing the draft or waking twice', async ({ page, watch }) => {
    await page.clock.install();
    const state = await delayedWake(page);
    const field = await draft(page, 200);
    const offline = page.locator('summary').filter({ hasText: 'Offline computers' });
    await expect(offline).toContainText('Offline computers (2)');
    await offline.tap();
    const wake = page.getByRole('button', { name: 'Wake build-box' });
    const refresh = page.getByRole('button', { name: 'Refresh computers' });
    await wake.tap();
    const pending = page.getByText('Wake request sent. Checking for build-box…');
    await expect(pending).toBeVisible();
    await capture(page, pending, 'checking');
    for (let check = 0; check < 6; check++) {
      await expect(wake).toBeDisabled();
      const before = state.reads;
      await page.clock.fastForward(5100);
      await expect.poll(() => state.reads).toBeGreaterThan(before);
      await expect(refresh).toBeEnabled();
    }
    const timeout = page.getByText('Still offline. Check the computer’s power and network, then refresh.');
    await expect(timeout).toBeVisible();
    await expect(wake).toBeEnabled();
    await expect(field).toHaveValue(prompt);
    await capture(page, timeout, 'timeout');
    state.online = true;
    await refresh.tap();
    await expect(offline).toContainText('Offline computers (1)');
    await expect(page.getByText('spare · Offline')).toBeVisible();
    await expect(wake).toHaveCount(0);
    await expect(timeout).toHaveCount(0);
    await capture(page, refresh, 'refreshed');
    await page.getByRole('button', { name: 'Choose project', exact: true }).tap();
    const dialog = page.getByRole('dialog', { name: 'Project & agent' });
    const project = dialog.getByRole('button', { name: /srv\/work\/anima/ });
    await project.tap();
    await expect(project).toHaveAttribute('aria-pressed', 'true');
    await dialog.getByLabel('Requested access').selectOption('ask');
    await dialog.getByRole('button', { name: 'Done', exact: true }).tap();
    await expect(field).toHaveValue(prompt);
    const start = page.getByRole('button', { name: 'Start thread' });
    await expect(start).toBeEnabled();
    await capture(page, field, 'ready');
    await capture(page, start, 'start-action');
    await start.tap({ trial: true });
    expect(state.wakes).toEqual(['dev-2']);
    expect(state.starts).toBe(0);
    expect(watch.pageErrors).toEqual([]);
  });
});
