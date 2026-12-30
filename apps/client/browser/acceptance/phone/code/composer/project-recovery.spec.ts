import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../../test-hub';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../../../synthetic/access';

// The node disappears after selection. Its synthetic inventory cannot provision a workspace even on retry.
async function installNode(page: Page) {
  const state = { available: true, submissions: 0 };
  const capacity = { cpuMillis: 1000, memoryBytes: 2 ** 30, storageBytes: 0, tasks: 256 };
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const query = route.request().postData() ?? '';
    if (/CodeWorkspaceSubmit|CodeNodeEnable|CodeNodeSubmit/.test(query)) {
      state.submissions++;
      return route.abort();
    }
    if (query.includes('CodeWorkspaceInventory')) {
      const managedNodeWorkspaces = { device: 'dev-2', available: state.available, workspaces: [], capacity };
      return route.fulfill({ json: { data: { managedNodeWorkspaces } } });
    }
    if (query.includes('CodeSignInSources')) {
      const source = { program: 'claude_code', deviceId: 'dev-1', state: 'SIGNED_IN', copy: 'PERMITTED' };
      return route.fulfill({ json: { data: { agentSignInSources: [source] } } });
    }
    await route.fallback();
  });
  return state;
}

async function capture(anchor: Locator, name: string) {
  const page = anchor.page();
  await expectPhoneFrame(page);
  await anchor.scrollIntoViewIfNeeded();
  await expect(anchor).toBeInViewport({ ratio: 1 });
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function draftProject(page: Page) {
  await page.goto('/code');
  await page.getByRole('button', { name: 'New project', exact: true }).tap();
  await page.getByLabel('Run on').selectOption({ label: 'build-box · Claude Code' });
  await expect(page.getByLabel('Sign-in source')).toHaveValue('dev-1');
  await page.getByLabel('Project name').fill('Clock');
  await page.getByLabel('First prompt').fill('Build a timer');
  await page.getByRole('button', { name: 'Add attachment' }).tap();
  await page.locator('.files input[type=file]').first().setInputFiles({
    name: 'timer.txt', mimeType: 'text/plain', buffer: Buffer.from('Count down from 60'),
  });
  await expect(page.getByRole('button', { name: 'Remove timer.txt' })).toBeVisible();
  await page.evaluate(() => document.fonts.ready);
}

for (const [width, height, theme, userAgent] of [[320, 700, 'dark', ANDROID], [390, 844, 'light', IPHONE]] as const) {
  test.describe('Project connection at ' + String(width) + 'px', () => {
    test.use({ signedIn: true, userAgent, hasTouch: true, reducedMotion: 'reduce', viewport: { width, height } });

    test('DS-10: retry a disconnected node and recover the unsent project after a capacity refusal', async ({ page, context, hub, watch }) => {
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      const node = await installNode(page);
      await draftProject(page);
      await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
      const start = page.getByRole('button', { name: 'Start thread', exact: true });
      await expect(start).toBeEnabled();
      node.available = false;
      await start.tap();
      const setup = page.getByRole('region', { name: 'Start project' });
      const retry = setup.getByRole('button', { name: 'Retry connection' });
      const back = setup.getByRole('button', { name: 'Back to project' });
      const alert = setup.getByRole('alert');
      await expect(alert).toHaveText('This computer is unavailable. Check its connection and try again.');
      await expect(retry).toBeEnabled();
      await capture(retry, 'disconnected');
      await expect(alert).toBeInViewport({ ratio: 1 });

      node.available = true;
      await retry.tap();
      await expect(alert).toHaveText('This node needs 2 GiB of workspace storage.');
      await expect(retry).toHaveCount(0);
      await capture(back, 'capacity');
      await expect(alert).toBeInViewport({ ratio: 1 });
      await back.tap();
      await expect(setup).toHaveCount(0);
      await expect(page.getByLabel('Project name')).toHaveValue('Clock');
      await expect(page.getByLabel('First prompt')).toHaveValue('Build a timer');
      await expect(page.getByLabel('Run on')).toBeDisabled();
      await expect(page.getByLabel('Run on').locator('option:checked')).toHaveText('build-box · Claude Code');
      const attachment = page.getByRole('button', { name: 'Remove timer.txt' });
      await capture(attachment, 'retained-draft');
      await attachment.tap();
      await expect(page.getByLabel('Run on')).toBeEnabled();
      expect(node.submissions).toBe(0);
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
