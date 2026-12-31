import type { Locator, Page } from '@playwright/test';
import { contrastRatio } from '../../../../../../design/src/contrast';
import { sampleInk } from '../../chat/draft/source-paint';
import { THREAD } from '../../../gallery/code-phone/answers';
import { onOperations } from '../../../gallery/steps';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE, IDS } from '../../../gallery/threads/scenario';
import { loadFixtures } from '../../../synthetic/fixtures';
import { answerGraphql } from '../../../synthetic/graphql/graphql-answers';
import { loadSchema } from '../../../synthetic/graphql/graphql-schema';
import { serveGraphqlSocket } from '../../../synthetic/graphql/graphql-socket';
import { newLive } from '../../../synthetic/graphql/live';
import { newHubState } from '../../../synthetic/model';
import { newRecording } from '../../../synthetic/recorder';
import { staticSite } from '../../../synthetic/static-files';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1440, height: 900 } });

// Match the desktop Link origin without opening a listener. The normal synthetic
// hub still refuses every other foreign origin and the client keeps its CSP.
const local = 'http://127.0.0.1:47103';

async function serveLink(page: Page) {
  const site = staticSite();
  const parts = {
    context: page.context(), schema: loadSchema(), state: newHubState(loadFixtures(), () => new Date()),
    recording: newRecording(), live: newLive(),
  };
  await page.route(local + '/**', route => {
    const request = route.request();
    const path = new URL(request.url()).pathname;
    if (path === '/graphql' && request.method() === 'POST') return answerGraphql(parts, route);
    if (request.method() === 'GET' || request.method() === 'HEAD') return route.fulfill(site.answer(path));
    return route.abort('blockedbyclient');
  });
  await page.routeWebSocket('ws://127.0.0.1:47103/graphql', socket => serveGraphqlSocket(parts, socket));
}

function linkedDesktop({ theme, origin }: { theme: string; origin: string }) {
  localStorage.setItem('anima.hubAddress', origin);
  localStorage.setItem('anima.theme', theme);
  localStorage.setItem('anima.enrollment.off:' + origin, '1');
  const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
    invoke: (command: string, args?: { action?: { call: string; change?: { change: string } } }) => Promise<unknown>;
  };
  const invoke = shell.invoke;
  const removals: string[] = [];
  Reflect.set(window, 'attemptedRemovals', removals);
  shell.invoke = (command, args) => {
    if (command === 'hub_listener_check') return Promise.resolve('own');
    if (command === 'daemon_keychain_waits') return Promise.resolve(false);
    if (command === 'link_status') return Promise.resolve({ joined: true, state: 'up', port: 47103, publicKey: 'fixture' });
    if (command === 'agent_runner_call' && args?.action?.call === 'change_listing' && args.action.change?.change === 'remove') {
      removals.push(command);
    }
    return invoke(command, args);
  };
}

async function installNodes(page: Page, theme: string) {
  const running = EVERY_STATE.running.filter(row => row['id'] === IDS.talked || row['id'] === IDS.working)
    .map(row => row['id'] === IDS.working ? { ...row, parent: IDS.talked } : row);
  await installDesktopShell(page.context(), {
    ...EVERY_STATE, rows: [], running, listings: EVERY_STATE.listings.filter(row => row['thread'] === IDS.talked),
    updates: EVERY_STATE.updates.filter(row => row['thread'] === IDS.talked || row['thread'] === IDS.working),
  });
  await page.context().addInitScript(linkedDesktop, { theme, origin: local });
  const desktop = { id: 'desk', name: 'studio', os: 'MACOS', host: 'fd00::10', metricsSource: 'DAEMON', status: 'UP' };
  const remote = { id: THREAD.summary.deviceId, name: 'build-box', os: 'LINUX', status: 'UP' };
  const offline = { id: 'away', name: 'field-laptop', os: 'WINDOWS', status: 'DOWN' };
  const pageInfo = { hasNextPage: false, endCursor: null };
  const edges = [offline, remote, desktop].map(node => ({ node }));
  const linkDevices = [{ key: 'fixture', address: desktop.host, name: desktop.name, path: 'DIRECT', streams: 0 }];
  const summaries = [{ ...THREAD.summary, state: 'needs_you' }, { ...THREAD.summary, deviceId: desktop.id, id: 'duplicate', title: 'Local mirror' }];
  const answers = {
    LinkDevices: { linkDevices },
    DeviceHosts: { devices: { edges: [{ node: desktop }], pageInfo } },
    SetDaemonNeed: { setDaemonNeed: { id: desktop.id, daemonNeed: null } },
    CodeInboxNodes: { devices: { edges, pageInfo } },
    CodeNodes: { devices: { edges, pageInfo } },
    MobileThreadInbox: { agentThreads: { nodes: summaries, pageInfo } },
    MobileThreadSummaryRefresh: { agentThread: THREAD },
  };
  for (const [operation, data] of Object.entries(answers)) {
    await onOperations(page, [operation], route => route.fulfill({ json: { data } }));
  }
  const reads: string[] = [];
  await onOperations(page, ['MobileThreadSnapshot'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { id: string } };
    reads.push(variables.id);
    return route.fulfill({ json: { data: { agentThread: THREAD } } });
  });
  return reads;
}

async function capture(target: Locator, name: string) {
  await expect(target).toBeFocused();
  await expect(target).toBeInViewport({ ratio: 1 });
  await expect(target).toHaveCSS('outline-style', 'solid');
  await expect(target).not.toHaveCSS('outline-width', '0px');
  await target.page().screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function groupedInbox(inbox: Locator, tab: string) {
  const page = inbox.page();
  const remote = inbox.getByRole('button', { name: /Review checkout changes before release/ });
  await expect(remote).toContainText('build-box');
  await expect(inbox.getByText('Local mirror')).toHaveCount(0);
  const group = page.getByRole('button', { name: 'Group by node' });
  await group.press('Enter');
  await expect(group).toHaveAttribute('aria-pressed', 'true');
  const heads = inbox.locator('li[data-node]');
  await expect(heads).toHaveText([/studio.*this computer.*2/, /build-box.*1/, /field-laptop.*Down/]);
  await expect(heads.last().getByRole('img', { name: 'Down' })).toBeVisible();
  const parent = inbox.locator('li[data-thread="' + IDS.talked + '"] button.main');
  const toggle = inbox.getByRole('button', { name: /child threads of Why does the gates run stop/ });
  const child = inbox.getByRole('button', { name: /Child of .*Fix the flaky batching test/ });
  await expect(child).toBeVisible();
  await parent.press('Shift+' + tab);
  await capture(toggle, 'grouped');
  const title = child.getByText('Fix the flaky batching test', { exact: true });
  await expect(title).toBeVisible();
  const [ink] = await sampleInk(title);
  if (!ink) throw new Error('Missing working thread title');
  expect(ink.opacity).toBe(1);
  expect(ink.background.alpha).toBe(255);
  expect(contrastRatio(ink.foreground.hex, ink.background.hex)).toBeGreaterThanOrEqual(4.5);
  await page.keyboard.press('Space');
  await expect(toggle).toHaveAttribute('aria-expanded', 'false');
  await expect(child).toHaveCount(0);
  await expect(heads.first()).toContainText('1');
  await capture(toggle, 'folded');
  await page.keyboard.press('Enter');
  await expect(toggle).toHaveAttribute('aria-expanded', 'true');
  await expect(child).toBeVisible();
  return { child, remote };
}

async function inspectRemote(row: Locator) {
  const page = row.page();
  await row.press('Enter');
  await expect(row).toHaveAttribute('aria-current', 'true');
  const heading = page.locator('[data-code-band] p').filter({ hasText: THREAD.summary.title });
  await expect(heading).toHaveText(THREAD.summary.title);
  await expect(heading).toBeInViewport({ ratio: 1 });
  await expect(page.getByText('No active thread', { exact: true })).toHaveCount(0);
  await expect(page.getByRole('note').filter({ hasText: 'This thread runs on build-box.' })).toContainText('after a handoff');
  await expect(page.getByText('12 tests passed.', { exact: true })).toBeVisible();
  await expect(page.getByRole('textbox', { name: /^Message/ })).toHaveCount(0);
  await row.press('Shift+F10');
  const menu = page.getByRole('menu', { name: 'Thread actions' });
  await expect(menu).toContainText('Pin, rename, archive or remove this thread on the computer that runs it.');
  await expect(menu.getByRole('menuitem', { name: 'Remove from the list' })).toHaveCount(0);
  await page.keyboard.press('Home');
  await capture(menu.getByRole('menuitem', { name: 'Copy thread ID' }), 'read-only');
  await page.keyboard.press('Escape');
  await expect(row).toBeFocused();
}

async function keepChild(child: Locator) {
  const page = child.page();
  await child.press('Enter');
  await expect(child).toHaveAttribute('aria-current', 'true');
  await expect(page.getByText(/This thread runs on build-box/)).toHaveCount(0);
  await expect(page.locator('[data-code-band]').getByText(THREAD.summary.title, { exact: true })).toHaveCount(0);
  await child.press('Shift+F10');
  await page.getByRole('menuitem', { name: 'Remove from the list', exact: true }).press('Enter');
  const dialog = page.getByRole('alertdialog', { name: 'Remove from the list' });
  await expect(dialog).toHaveAccessibleDescription(/session files.*stay on disk/i);
  const keep = dialog.getByRole('button', { name: 'Keep it' });
  await expect(keep).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(dialog.getByRole('button', { name: 'Remove from the list' })).toBeFocused();
  await page.keyboard.press('Shift+Tab');
  await capture(keep, 'keep-child');
  await page.keyboard.press('Enter');
  await expect(dialog).toBeHidden();
  await expect(child).toBeFocused();
  await expect(child).toHaveAttribute('aria-current', 'true');
  expect(await page.evaluate(() => Reflect.get(window, 'attemptedRemovals'))).toEqual([]);
}

async function inspectDestinations(inbox: Locator, tab: string) {
  const page = inbox.page();
  await inbox.getByRole('button', { name: 'New thread' }).press('Enter');
  const dest = page.getByRole('group', { name: 'Project and computer' });
  const trigger = dest.getByRole('button', { name: 'This computer' });
  await trigger.press('Enter');
  const menu = page.getByRole('menu', { name: 'Node', exact: true });
  await expect(menu.getByRole('menuitemradio', { name: /field-laptop.*Down/ })).toBeDisabled();
  await expect(menu.getByRole('menuitemradio', { checked: true })).toBeFocused();
  await page.keyboard.press(tab);
  await capture(menu.getByRole('menuitemradio', { name: /build-box.*Up/ }), 'destinations');
  await page.keyboard.press('Escape');
  await expect(menu).toBeHidden();
  await expect(trigger).toBeFocused();
}

for (const theme of ['dark', 'light'] as const) {
  test('TH183: distinguish a remote transcript from a removable local child in ' + theme, async ({ page, browserName, watch, hub }) => {
    await serveLink(page);
    const reads = await installNodes(page, theme);
    await page.goto(local + '/code');
    const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
    await expect(inbox).toBeVisible();
    await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
    expect(await page.evaluate(() => matchMedia('(prefers-reduced-motion: reduce)').matches)).toBe(true);
    await expect(page.locator('html')).not.toHaveAttribute('data-motion', 'full');
    await page.evaluate(() => document.fonts.ready);
    const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    const { remote, child } = await groupedInbox(inbox, tab);
    await inspectRemote(remote);
    expect(reads).toContain(THREAD.summary.id);
    expect(new Set(reads)).toEqual(new Set([THREAD.summary.id]));
    await keepChild(child);
    await inspectDestinations(inbox, tab);
    expect(hub.recording.foreignRequests).toBe(0);
    expect(watch.pageErrors).toEqual([]);
  });
}
