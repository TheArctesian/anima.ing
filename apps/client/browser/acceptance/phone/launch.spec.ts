import type { Page } from '@playwright/test';
import { expect, test } from '../../test-hub';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installCodeAnswers } from '../../gallery/code-phone/answers';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';

test.use({
  signedIn: true, hasTouch: true, reducedMotion: 'reduce',
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148',
});

test.beforeEach(async ({ context }) => {
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
});

async function launchReplies(page: Page) {
  const starts: string[] = [], reads: string[] = [], commands: string[] = [];
  let bound = false, recorded = false;
  await page.route(`${HUB_ORIGIN}/graphql`, async route => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: { input: { launch: string }; launch: string; command: string } };
    if (query.includes('MobileRemoteStart')) {
      starts.push(variables.input.launch);
      return route.fulfill({ json: { data: { startAgentThread: { launch: variables.input.launch, state: 'queued', binding: 'waiting' } } } });
    }
    if (query.includes('MobileRemoteLaunch')) {
      reads.push(variables.launch);
      const receipt = bound ? { state: 'started', binding: 'bound', thread: 'attention', firstCommand: 'first' } : { state: 'queued', binding: 'waiting' };
      return route.fulfill({ json: { data: { agentThreadLaunch: { launch: variables.launch, ...receipt } } } });
    }
    if (query.includes('MobileRemoteCommand')) {
      commands.push(variables.command);
      return route.fulfill({ json: { data: { agentThreadCommand: { command: variables.command, state: recorded ? 'recorded' : 'delivered' } } } });
    }
    return route.fallback();
  });
  return { starts, reads, commands, bind: () => { bound = true; }, record: () => { recorded = true; } };
}

test('phone History identifies a pending start without reloading the inbox', async ({ page, watch }, info) => {
  const { starts } = await launchReplies(page);
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto('/code');
  const action = (name: string) => page.getByRole('button', { name, exact: true });
  await action('New thread').tap();
  await action('Choose project').tap();
  await page.getByRole('button', { name: /srv\/work\/anima/ }).tap();
  await page.getByLabel('Requested access').selectOption('ask');
  await action('Done').tap();
  await page.getByLabel('First prompt').fill('Check changes');
  await action('Start thread').tap();
  const queued = page.getByText('Waiting for the computer to accept the start.');
  await expect(queued).toBeVisible();
  await action('History').tap();
  const sheet = page.getByRole('dialog', { name: 'History' });
  const check = sheet.getByRole('button', { name: 'Check previous start' });
  await expect(check).toBeVisible();
  await expect(sheet).toHaveCSS('opacity', '1');
  await check.tap({ trial: true });
  await expect(check).toBeInViewport({ ratio: 1 });
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  await page.screenshot({ path: info.outputPath('pending.png'), animations: 'disabled' });
  await check.tap();
  await expect(sheet).toHaveCount(0);
  await expect(queued).toBeVisible();
  expect(starts).toHaveLength(1);
  expect(watch.pageErrors).toEqual([]);
});

test('phone starts with a blank draft after opening a confirmed project without reload', async ({ page, watch }, info) => {
  const { starts, bind, record } = await launchReplies(page);
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto('/code');
  const project = page.getByRole('button', { name: 'New project', exact: true });
  await project.tap();
  const name = page.getByLabel('Project name', { exact: true });
  const prompt = page.getByLabel('First prompt');
  await name.fill('Clock');
  await prompt.fill('Build a timer');
  await page.getByRole('button', { name: 'Start thread' }).tap();
  await expect(page.getByText('Waiting for the computer to accept the start.')).toBeVisible();
  bind();
  record();
  await page.getByRole('button', { name: 'Check start status' }).tap();
  await expect(page.getByText(/First prompt · The computer confirmed/)).toBeVisible();
  await page.getByRole('link', { name: 'Open thread' }).tap();
  await page.getByRole('link', { name: 'New thread' }).tap();
  await expect(prompt).toHaveValue('');
  await project.tap();
  await expect(name).toHaveValue('');
  await expect(prompt).toHaveValue('');
  await page.screenshot({ path: info.outputPath('fresh.png'), animations: 'disabled' });
  expect(starts).toHaveLength(1);
  expect(watch.pageErrors).toEqual([]);
});

for (const width of [320, 390]) {
  test(`phone ${width}px restores the queued start after reload and checks its first command without resending`, async ({ page, watch }) => {
    const { starts, reads, commands, bind, record } = await launchReplies(page);
    await page.setViewportSize({ width, height: width === 320 ? 568 : 844 });
    await page.goto('/code');
    await page.getByRole('button', { name: 'New project' }).tap();
    await page.getByLabel('Project name').fill('Clock');
    await page.getByLabel('First prompt').fill('Build a timer');
    await page.getByRole('button', { name: 'Start thread' }).tap();
    const queued = page.getByText('Waiting for the computer to accept the start.');
    await expect(queued).toBeVisible();
    await page.evaluate(() => document.fonts.ready);
    await page.waitForLoadState('networkidle');
    await page.reload();
    await expect(queued).toBeVisible();
    if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    await checkHeader(page);
    const check = page.getByRole('button', { name: 'Check start status' });
    await check.evaluate(el => el.scrollIntoView({ block: 'center' }));
    await expect(check).toBeInViewport({ ratio: 1 });
    expect(await check.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);

    await page.screenshot({ path: test.info().outputPath('queued.png') });
    bind();
    await check.tap();
    await expect(page.getByText(/First prompt · Sent to the computer/)).toBeVisible();
    record();
    await page.evaluate(() => window.dispatchEvent(new Event('online')));
    await expect(page.getByText(/First prompt · The computer confirmed/)).toBeVisible();
    await expect(page.getByRole('link', { name: 'Open thread' })).toHaveAttribute('href', '/code?thread=attention');
    await page.getByRole('link', { name: 'Open thread' }).evaluate(el => el.scrollIntoView({ block: 'center' }));
    await expect(page.getByRole('link', { name: 'Open thread' })).toBeInViewport({ ratio: 1 });
    await page.screenshot({ path: test.info().outputPath('confirmed.png') });
    expect(starts).toHaveLength(1);
    expect(new Set(reads)).toEqual(new Set(starts));
    expect(new Set(commands)).toEqual(new Set(['first']));
    expect(watch.pageErrors).toEqual([]);
  });

  test(`interrupted project at ${width}px can be reviewed and dismissed without another start`, async ({ page, watch }) => {
    const writes: string[] = [];
    await page.route(`${HUB_ORIGIN}/graphql`, async route => {
      const query = route.request().postData() ?? '';
      if (query.includes('CodeWorkspaceInventory')) {
        const inventory = { device: 'dev-2', available: true, workspaces: [],
          capacity: { cpuMillis: 1000, memoryBytes: 2 ** 30, storageBytes: 0, tasks: 256 } };
        return route.fulfill({ json: { data: { managedNodeWorkspaces: inventory } } });
      }
      if (query.includes('CodeSignInSources')) {
        const source = { program: 'claude_code', deviceId: 'dev-1', state: 'SIGNED_IN', copy: 'PERMITTED' };
        return route.fulfill({ json: { data: { agentSignInSources: [source] } } });
      }
      if (query.includes('mutation ')) writes.push(query);
      return route.fallback();
    });
    await page.setViewportSize({ width, height: width === 320 ? 568 : 844 });
    await page.goto('/code');
    await page.getByRole('button', { name: 'New project' }).tap();
    await page.getByLabel('Run on').selectOption({ label: 'build-box · Claude Code' });
    await expect(page.getByLabel('Sign-in source')).toHaveValue('dev-1');
    await page.getByLabel('Project name').fill('Clock');
    await page.getByLabel('First prompt').fill('Build a timer');
    await page.getByRole('button', { name: 'Start thread' }).tap();
    await expect(page.getByRole('alert')).toContainText('2 GiB');
    await page.goBack();
    const panel = page.getByRole('region', { name: 'Interrupted project' });
    await expect(panel).toContainText('Review setup before continuing.');
    if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
    expect(await panel.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
    await page.screenshot({ path: test.info().outputPath('interrupted.png') });
    await panel.getByRole('button', { name: 'Review project' }).tap();
    await expect(page.getByLabel('First prompt')).toHaveValue('Build a timer');
    await page.getByRole('button', { name: 'Back to Code' }).tap();
    await panel.getByRole('button', { name: 'Dismiss' }).tap();
    await expect(panel).toHaveCount(0);
    expect(writes).toEqual([]);
    expect(watch.pageErrors).toEqual([]);
  });
}

async function checkHeader(page: Page) {
  const title = page.getByRole('heading', { name: 'Anima Code' });
  await expect(title).toBeVisible();
  expect(await title.evaluate(el => {
    const range = document.createRange();
    range.selectNodeContents(el);
    return range.getClientRects().length;
  })).toBeLessThanOrEqual(2);
  const form = page.getByRole('region', { name: 'Start a conversation' });
  expect(await form.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true);
  await page.screenshot({ path: test.info().outputPath('header.png') });
}
