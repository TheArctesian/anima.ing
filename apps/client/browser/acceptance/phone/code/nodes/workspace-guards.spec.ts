import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../../test-hub';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';
import { onOperations } from '../../../../gallery/steps';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';

const capacity = { storageBytes: 4 * 2 ** 30, memoryBytes: 2 ** 30, cpuMillis: 1000, tasks: 64 };
const tools = {
  receivedAt: '2026-11-01T09:00:00Z',
  apple: { simulatorRuntimes: { state: 'UNSUPPORTED' }, deviceTypes: { state: 'UNSUPPORTED' } },
  android: { emulator: { state: 'MISSING', version: null }, sdkPackages: { state: 'TIMED_OUT' } },
};

async function nodes(page: Page) {
  const writes: string[] = [];
  await onOperations(page, ['CodeWorkspaceSubmit', 'CodeNodeEnable', 'CodeNodeSubmit'], async route => {
    writes.push(route.request().url());
    await route.abort();
  });
  await onOperations(page, ['CodeNodeWorkspaces'], route => route.fulfill({ json: { data: { managedCodeWorkspaces: [] } } }));
  await onOperations(page, ['CodeWorkspaceInventory'], async route => {
    const { variables } = route.request().postDataJSON() as { variables: { device: string } };
    const device = variables.device;
    const managedNodeWorkspaces = { device, available: device === 'dev-2', capacity, workspaces: [] };
    await route.fulfill({ json: { data: { managedNodeWorkspaces } } });
  });
  let checks = 0;
  await onOperations(page, ['CodeMobileInventory'], async route => {
    const capabilities = [{ device: { id: 'dev-2' }, mobileTools: ++checks === 1 ? null : tools }];
    await route.fulfill({ json: { data: { capabilities } } });
  });
  return writes;
}

async function reveal(item: Locator) {
  await item.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await expect(item).toBeInViewport({ ratio: 1 });
  await expect.poll(() => item.evaluate(node => {
    const box = node.getBoundingClientRect();
    const x = box.left + box.width / 2;
    return [box.top + 2, box.bottom - 2].every(y => node.contains(document.elementFromPoint(x, y)));
  })).toBe(true);
}

async function capture(page: Page, name: string) {
  await expect(page.getByRole('group', { name: 'Window', exact: true })).toHaveCount(0);
  await expect(page.getByRole('button', { name: /^(Minimi[sz]e|Maximi[sz]e|Restore|Close) window$/ })).toHaveCount(0);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function switchComputer(panel: Locator) {
  const node = panel.getByRole('combobox', { name: 'Node', exact: true });
  await expect(node).toHaveValue('dev-2');
  await expect(node.locator('option:checked')).toHaveText('build-box');
  const other = node.locator('optgroup[label="Other computers (no managed workspaces)"]');
  await expect(other.locator('option')).toHaveText('studio-mac');
  await node.selectOption('dev-1');
  const manage = panel.getByText('Manage workspaces', { exact: true });
  await manage.tap();
  const reason = panel.getByText(/Managed workspaces need Anima OS, and studio-mac/);
  await expect(reason).toBeVisible();
  await expect(reason).toContainText('Check another computer above');
  await expect(reason).not.toContainText('No computer on this hub runs Anima OS yet');
  await expect(panel.getByRole('button', { name: 'New workspace' })).toHaveCount(0);
  await reveal(reason);
  await capture(panel.page(), 'unsupported');
  await reveal(node);
  await node.selectOption('dev-2');
  await expect(reason).toHaveCount(0);
  await expect(node.locator('option:checked')).toHaveText('build-box');
}

async function inventory(panel: Locator) {
  const summary = panel.getByText('Mobile device inventory', { exact: true });
  await summary.tap();
  await expect(panel.getByText('This node has not reported mobile tools.')).toBeVisible();
  const refresh = panel.getByRole('button', { name: 'Refresh device inventory' });
  await reveal(refresh);
  await refresh.tap();
  await expect(panel.getByText('Simulator runtimes · Unsupported on this node')).toBeVisible();
  await expect(panel.getByText('Emulator · Tool missing')).toBeVisible();
  const timedOut = panel.getByText('SDK packages · Read timed out');
  await expect(timedOut).toBeVisible();
  await reveal(timedOut);
  await expect(refresh).toBeEnabled();
  await capture(panel.page(), 'inventory');
  await reveal(summary);
  await summary.tap();
}

async function prepare(panel: Locator) {
  await panel.getByText('Manage workspaces', { exact: true }).tap();
  const create = panel.getByRole('button', { name: 'New workspace', exact: true });
  await expect(create).toBeEnabled();
  await reveal(create);
  await create.tap();
  const storage = panel.getByLabel('Storage limit');
  const prepareButton = panel.getByRole('button', { name: 'Prepare workspace' });
  await storage.selectOption({ label: '8 GiB' });
  const warning = panel.getByText('Choose a smaller storage limit or another node.');
  await expect(prepareButton).toBeDisabled();
  await reveal(warning);
  await capture(panel.page(), 'over-capacity');
  await storage.selectOption({ label: '4 GiB' });
  await expect(warning).toHaveCount(0);
  const repo = panel.getByLabel('Public GitHub repository (optional)');
  const commit = panel.getByLabel('Commit SHA');
  await repo.fill('acme/demo');
  await expect(commit).toHaveJSProperty('required', true);
  await commit.fill('abc123');
  await expect(prepareButton).toBeEnabled();
  await reveal(prepareButton);
  await prepareButton.tap();
  const issue = panel.getByRole('alert');
  await expect(issue).toHaveText('Enter a GitHub repository as owner/repository and its full 40-character commit SHA.');
  await expect(repo).toHaveValue('acme/demo');
  await expect(commit).toHaveValue('abc123');
  await reveal(issue);
  await capture(panel.page(), 'short-commit');
}

for (const [width, height, theme, userAgent] of [[320, 740, 'dark', ANDROID], [390, 844, 'light', IPHONE]] as const) {
  test.describe('Phone node settings at ' + String(width) + 'px', () => {
    test.use({ signedIn: true, hasTouch: true, userAgent, reducedMotion: 'reduce', viewport: { width, height } });

    test('switch computers, refresh mobile tools and reject unsafe workspace drafts locally', async ({ page, context, hub, watch }) => {
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      const writes = await nodes(page);
      await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
      await page.goto('/code');
      const enter = page.getByRole('button', { name: 'Code on a node', exact: true });
      await enter.tap();
      const code = page.getByRole('region', { name: 'Code on a node' });
      const panel = code.locator('aside[aria-label="Execution location"]');
      await expect(panel).toBeVisible();
      await expect(code.getByRole('button', { name: 'Start', exact: true })).toBeDisabled();
      await switchComputer(panel);
      await inventory(panel);
      await prepare(panel);
      await code.getByRole('button', { name: 'Close settings' }).tap();
      await expect(panel).toHaveCount(0);
      await expect(code.getByRole('button', { name: 'build-box' })).toHaveAttribute('aria-expanded', 'false');
      await capture(page, 'collapsed');
      const markers = await code.locator('[data-tauri-drag-region]').count();
      await code.getByRole('button', { name: 'Close and return to Code' }).tap();
      await expect(enter).toBeVisible();
      await expectPhoneFrame(page);
      expect(writes).toEqual([]);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
      expect(markers).toBe(0);
    });
  });
}
