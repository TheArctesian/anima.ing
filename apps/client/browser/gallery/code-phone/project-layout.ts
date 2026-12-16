import { expect, type Page } from '@playwright/test';

import { HUB_ORIGIN } from '../../synthetic/access';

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
  const model = page.getByLabel('Model for new sessions');
  await page.getByText('Model', { exact: true }).click();
  await model.fill('test-model');
  await page.getByText('Model · test-model').click();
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

export async function largeProject(page: Page): Promise<void> {
  await page.addStyleTag({ content: 'html { font-size: 150% !important; }' });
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
  await page.addStyleTag({ content: 'html { font-size: 200% !important; }' });
  await checkWidth(page);
  await submit.click({ trial: true });
  await page.addStyleTag({ content: 'html { font-size: 150% !important; }' });
  await page.setViewportSize(size);
  const back = page.getByRole('button', { name: 'Back to Code' });
  await back.click();
  await page.getByRole('button', { name: 'New project' }).click();
  await expect(name).toHaveValue('Clock');
  await expect(page.getByLabel('First prompt')).toHaveValue('Build a timer');
}

async function checkWidth(page: Page) {
  const form = page.locator('.new-conversation');
  expect(await form.evaluate((element) => element.scrollWidth <= element.clientWidth + 1)).toBe(true);
  const controls = form.locator('input, select, textarea, button');
  const small = await controls.evaluateAll((items) => items.filter((item) => {
    const box = item.getBoundingClientRect();
    return box.width > 0 && (box.width < 44 || box.height < 44);
  }).map((item) => item.getAttribute('aria-label')));
  expect(small).toEqual([]);
}

export async function customLocation(page: Page): Promise<void> {
  const root = { device: 'dev-1', project: 'p2', folder: '/Users/you/Anima-Workspaces', program: 'codex', expiresAt: '2099-01-01T00:00:00Z' };
  const child = { ...root, folder: root.folder + '/Design' };
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    if (!route.request().postData()?.includes('MobileRemoteTargets')) return route.fallback();
    await route.fulfill({ json: { data: { agentThreadStartTargets: [
      root, child, { ...child, project: 'different', folder: root.folder + '/Other' },
      { ...child, folder: child.folder + '/Deep' },
    ] } } });
  });
  await page.getByRole('button', { name: 'New project' }).click();
  const select = page.getByLabel('Project location');
  await expect(select.locator('option')).toHaveCount(2);
  await select.selectOption({ label: child.folder });
  await page.getByLabel('Project name').fill('Clock');
  await page.getByLabel('First prompt').fill('Build a timer');
  const start = page.getByRole('button', { name: 'Start thread' });
  await expect(start).toBeEnabled();
  await checkWidth(page);
  await page.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    if (!route.request().postData()?.includes('MobileRemoteStart')) return route.fallback();
    await route.fulfill({ json: { errors: [{ message: 'Test refusal', extensions: { code: 'VALIDATION' } }] } });
  });
  const launch = page.waitForRequest((request) => request.postData()?.includes('MobileRemoteStart') === true);
  await start.click();
  expect((await launch).postDataJSON()).toMatchObject({ variables: { input: { folder: child.folder + '/Clock', access: 'ask' } } });
  await page.getByRole('button', { name: 'Back to Code' }).click();
  await page.getByRole('button', { name: 'New project' }).click();
  await expect(select).toHaveValue(JSON.stringify([child.device, child.project, child.folder, child.program]));
  await expect(page.getByLabel('First prompt')).toHaveValue('Build a timer');
}
