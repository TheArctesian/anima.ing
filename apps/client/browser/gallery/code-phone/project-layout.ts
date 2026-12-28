import { expect, type Page } from '@playwright/test';

import { HUB_ORIGIN } from '../../synthetic/access';

async function chooseModel(page: Page) {
  const model = page.getByLabel('Model for new sessions');
  const disclosure = page.locator('summary').filter({ hasText: /^Model/ });
  const chevron = disclosure.locator('svg[aria-hidden="true"]');
  await expect(chevron).toBeVisible();
  await page.getByText('Model', { exact: true }).click();
  await expect(chevron).toHaveCSS('transform', 'matrix(-1, 0, 0, -1, 0, 0)');
  await model.fill('test-model');
  await page.getByText('Model · test-model').click();
  await expect(chevron).toHaveCSS('transform', 'none');
  await expect(model).toBeHidden();
  return model;
}

export async function managedProject(page: Page): Promise<void> {
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const body = route.request().postData() ?? '';
    if (body.includes('CodeWorkspaceInventory')) {
      const inventory = { device: 'dev-2', available: true, workspaces: [],
        capacity: { cpuMillis: 1000, memoryBytes: 2 ** 30, storageBytes: 0, tasks: 256 } };
      await route.fulfill({ json: { data: { managedNodeWorkspaces: inventory } } });
    } else if (body.includes('CodeSignInSources')) {
      const source = { program: 'claude_code', deviceId: 'dev-1', state: 'SIGNED_IN', copy: 'PERMITTED' };
      await route.fulfill({ json: { data: { agentSignInSources: [source] } } });
    } else await route.fallback();
  });
  await page.getByRole('button', { name: 'New project' }).click();
  await page.getByLabel('Run on').selectOption({ label: 'build-box · Claude Code' });
  await expect(page.getByLabel('Sign-in source')).toHaveValue('dev-1');
  await page.getByLabel('Project name').fill('Clock');
  await page.getByLabel('First prompt').fill('Build a timer');
  const model = await chooseModel(page);
  await page.getByLabel('Add attachment').click();
  await expect(page.locator('input[capture="environment"]')).toHaveAttribute('accept', 'image/*');
  await checkWidth(page);
  await page.locator('.files input[type=file]').first().setInputFiles({
    name: 'long-attachment-name-that-wraps-on-a-small-screen.txt', mimeType: 'text/plain', buffer: Buffer.from('example'),
  });
  await page.getByLabel('First prompt').evaluate((textarea) => {
    const data = new DataTransfer();
    data.items.add(new File(['test'], 'paste.png', { type: 'image/png' }));
    textarea.dispatchEvent(new ClipboardEvent('paste', { clipboardData: data, bubbles: true }));
  });
  await expect(page.getByLabel('Remove paste.png')).toBeVisible();
  await checkWidth(page);
  await page.getByRole('button', { name: 'Start thread' }).click();
  await expect(page.getByRole('alert')).toContainText('2 GiB');
  await page.getByRole('button', { name: 'Back to project' }).click();
  await expect(page.getByLabel('First prompt')).toHaveValue('Build a timer');
  await expect(page.getByLabel('Project name')).toHaveValue('Clock');
  await expect(model).toHaveValue('test-model');
  await expect(page.getByLabel('Run on')).toBeDisabled();
  await restoreAfterReload(page);
  await page.getByLabel('Remove paste.png').click();
  await page.getByLabel(/Remove long-attachment/).click();
  await expect(page.getByLabel('Run on')).toBeEnabled();
  const source = page.getByLabel('Sign-in source');
  await expect(source).toHaveValue('dev-1');
  await source.selectOption('');
  await page.getByRole('button', { name: 'Start thread' }).click();
  await expect(page.getByRole('alert')).toContainText('2 GiB');
  await page.getByRole('button', { name: 'Back to project' }).click();
  await expect(source).toHaveValue('');
  await source.selectOption('dev-1');
  await expect(page.getByRole('button', { name: 'Start thread' })).toBeInViewport({ ratio: 0.99 });
  await checkWidth(page);
}

// WebKit can attribute an unrelated blocked store lookup to addStyleTag.
async function scaleText(page: Page, percent: 150 | 200) {
  await page.evaluate(size => document.documentElement.style.setProperty('font-size', String(size) + '%', 'important'), percent);
  await expect(page.locator('html')).toHaveCSS('font-size', percent === 150 ? '24px' : '32px');
}

export async function largeProject(page: Page): Promise<void> {
  await scaleText(page, 150);
  await page.getByRole('button', { name: 'New project' }).click();
  const name = page.getByLabel('Project name');
  await name.fill('../invalid');
  await expect(page.getByText(/Start with a letter/)).toBeVisible();
  await expect(page.getByRole('button', { name: 'Start thread' })).toBeDisabled();
  await expect(page.getByText(/LongComputerName/).first()).toBeAttached();
  await checkWidth(page);
  await name.fill('Clock');
  await page.getByLabel('First prompt').fill('Build a timer');
  const size = page.viewportSize();
  if (!size) throw new Error('Missing viewport');
  await page.setViewportSize({ width: size.width, height: 300 });
  const submit = page.getByRole('button', { name: 'Start thread' });
  await submit.scrollIntoViewIfNeeded();
  await expect(submit).toBeInViewport({ ratio: 0.99 });
  await submit.click({ trial: true });
  await checkWidth(page);
  await scaleText(page, 200);
  await checkWidth(page);
  await submit.click({ trial: true });
  await scaleText(page, 150);
  await page.setViewportSize(size);
  const back = page.getByRole('button', { name: 'Back to Code' });
  await back.click();
  await page.getByRole('button', { name: 'New project' }).click();
  await expect(name).toHaveValue('Clock');
  await expect(page.getByLabel('First prompt')).toHaveValue('Build a timer');
}

async function checkWidth(page: Page, selector = '.new-conversation') {
  const form = page.locator(selector);
  expect(await form.evaluate((element) => element.scrollWidth <= element.clientWidth + 1)).toBe(true);
  const controls = form.locator('input, select, textarea, button');
  const small = await controls.evaluateAll((items) => items.filter((item) => {
    const box = item.getBoundingClientRect();
    return box.width > 0 && (box.width < 44 || box.height < 44);
  }).map((item) => item.getAttribute('aria-label')));
  expect(small).toEqual([]);
}

export async function customLocation(page: Page, refusal = false): Promise<void> {
  const root = { device: 'dev-1', project: 'p2', folder: '/Users/you/Anima-Workspaces-501', program: 'codex', expiresAt: '2099-01-01T00:00:00Z' };
  const child = { ...root, folder: root.folder + '/Design/Deep' };
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    if (!route.request().postData()?.includes('MobileRemoteTargets')) return route.fallback();
    await route.fulfill({ json: { data: { agentThreadStartTargets: [
      root, child, { ...child, project: 'different', folder: root.folder + '/Other' },
      { ...root, folder: root.folder + '/Design' }, { ...root, folder: root.folder + '/../Other' },
    ] } } });
  });
  await page.getByRole('button', { name: 'New project' }).click();
  const select = page.getByLabel('Project location');
  await expect(select.locator('option')).toHaveCount(3);
  await select.selectOption({ label: child.folder });
  await page.getByLabel('Project name').fill('Clock');
  await page.getByLabel('First prompt').fill('Build a timer');
  const start = page.getByRole('button', { name: 'Start thread' });
  await expect(start).toBeEnabled();
  await page.getByLabel('Add attachment').click();
  await page.locator('.files input[type=file]').first().setInputFiles({
    name: 'notes.txt', mimeType: 'text/plain', buffer: Buffer.from('hello'),
  });
  await expect(page.getByLabel('Remove notes.txt')).toBeVisible();
  await checkWidth(page);
  let batch = '';
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    if (route.request().postData()?.includes('MobileRemotePart')) {
      const body = route.request().postDataJSON() as { variables: { input: { batch: string } } };
      expect(body.variables.input).toMatchObject({ name: 'notes.txt', bytes: 'aGVsbG8=', total: 1 });
      batch = body.variables.input.batch;
      return route.fulfill({ json: { data: { uploadAgentThreadPart: true } } });
    }
    if (!route.request().postData()?.includes('MobileRemoteStart')) return route.fallback();
    await route.fulfill({ json: { errors: [{ message: 'Test refusal', extensions: { code: 'target_unavailable' } }] } });
  });
  if (refusal) await scaleText(page, 150);
  const launch = page.waitForRequest((request) => request.postData()?.includes('MobileRemoteStart') === true);
  await start.click();
  expect((await launch).postDataJSON()).toMatchObject({ variables: { input: { folder: child.folder + '/Clock', access: 'ask', files: batch } } });
  const guidance = page.getByText(/Refresh the computer and folder list/);
  await expect(guidance).toBeVisible();
  if (refusal) {
    await expect(page.getByRole('button', { name: 'Refresh list' })).toBeInViewport({ ratio: 0.99 });
    await expect(guidance).toBeInViewport({ ratio: 0.99 });
    await expect(page.getByRole('button', { name: 'Back to Code' })).toBeInViewport();
    await checkWidth(page);
    return;
  }
  await page.getByRole('button', { name: 'Refresh list' }).click();
  await expect(guidance).toHaveCount(0);
  await expect(start).toBeEnabled();
  await expect(page.getByLabel('Remove notes.txt')).toBeVisible();
  await page.getByRole('button', { name: 'Back to Code' }).click();
  await page.getByRole('button', { name: 'New project' }).click();
  await expect(page.getByLabel('Remove notes.txt')).toBeVisible();
  await expect(select).toHaveValue(JSON.stringify([child.device, child.project, child.folder, child.program]));
  await expect(page.getByLabel('First prompt')).toHaveValue('Build a timer');
}

async function restoreAfterReload(page: Page) {
  await page.waitForTimeout(600);
  await page.reload();
  await expect(page.getByLabel('First prompt')).toHaveValue('Build a timer');
  await expect(page.getByLabel('Project name')).toHaveValue('Clock');
  await expect(page.getByLabel('Sign-in source')).toHaveValue('dev-1');
  await expect(page.getByLabel('Remove paste.png')).toBeVisible();
  await checkWidth(page);
}

export async function savedProject(page: Page): Promise<void> {
  let permitted = false;
  const project = { name: 'Calendar', source: '11111111-1111-4111-8111-111111111111', program: 'claude_code' };
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const body = route.request().postData() ?? '';
    if (body.includes('CodeWorkspaceInventory')) {
      const workspace = '22222222-2222-4222-8222-222222222222';
      const row = { workspace, request: '33333333-3333-4333-8333-333333333333', phoneProject: project,
        action: { kind: 'prepare', storage_bytes: 2 ** 31 }, state: 'completed',
        receipt: { result: { workspace, generation: 0, phase: 'prepared' } } };
      await route.fulfill({ json: { data: { managedNodeWorkspaces: { device: 'dev-2', available: true, workspaces: [row] } } } });
    } else if (body.includes('CodeSignInSources')) {
      const source = { program: project.program, deviceId: project.source, state: 'SIGNED_IN', copy: 'PERMITTED' };
      await route.fulfill({ json: { data: { agentSignInSources: permitted ? [source] : [] } } });
    } else await route.fallback();
  });
  await page.getByRole('button', { name: 'New project' }).click();
  await page.getByLabel('Open saved project').selectOption('0');
  await expect(page.getByLabel('Project name')).toHaveValue(project.name);
  await expect(page.getByRole('alert')).toContainText('saved sign-in is unavailable');
  await page.getByLabel('First prompt').fill('Check the calendar');
  await expect(page.getByRole('button', { name: 'Start thread' })).toBeDisabled();
  permitted = true;
  await page.getByRole('button', { name: 'Retry sign-in check' }).click();
  await expect(page.getByLabel('Sign-in source')).toHaveValue(project.source);
  await page.getByLabel('First prompt').fill('');
  await expect(page.getByRole('button', { name: 'Open project' })).toBeEnabled();
  await expect(page.getByRole('button', { name: 'Open project' })).toBeInViewport({ ratio: 0.99 });
  await checkWidth(page);
}

export async function reconnect(page: Page): Promise<void> {
  const sharing = { codex: { source: 'dev-2', available: false, expiresAt: '2026-11-01T00:00:00Z' } };
  const row = { workspace: '0190a000-0000-7000-8002-000000000003', generation: 1, ready: true, enabled: true, sharing };
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    if (route.request().postData()?.includes('CodeNodeWorkspaces')) {
      await route.fulfill({ json: { data: { managedCodeWorkspaces: [row] } } });
    } else await route.fallback();
  });
  await page.getByRole('button', { name: 'Code on a node' }).click();
  const renew = page.getByRole('button', { name: 'Reconnect Codex' });
  await expect(renew).toBeInViewport({ ratio: 0.99 });
  await page.getByLabel('Describe the coding task').fill('Check the checkout screen');
  await expect(page.getByRole('button', { name: 'Start', exact: true })).toBeDisabled();
  await expect(page.getByRole('button', { name: 'Start', exact: true })).toBeInViewport({ ratio: 0.99 });
  await checkWidth(page, '.node-conversation');
}
