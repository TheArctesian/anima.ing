import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../../test-hub';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { ANDROID, expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../../../synthetic/access';

const draft = 'Check the checkout flow without editing it.';

async function emptyInventory(page: Page) {
  const state = { available: false, starts: 0, reads: 0 };
  const target = {
    device: 'dev-1', project: 'github.com/acme/storefront', folder: '/srv/work/Storefront',
    program: 'claude_code', expiresAt: new Date(Date.now() + 3_600_000).toISOString(),
  };
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const operation = route.request().postData();
    if (operation?.includes('MobileRemoteStart')) state.starts++;
    if (!operation?.includes('MobileRemoteTargets')) return route.fallback();
    state.reads++;
    await route.fulfill({ json: { data: { agentThreadStartTargets: state.available ? [target] : [] } } });
  });
  return state;
}

async function capture(page: Page, name: string, control: Locator) {
  // Initial focus and dialog entry can still move the scroll container.
  await expect(async () => {
    await control.evaluate(el => el.scrollIntoView({ block: 'center', behavior: 'instant' }));
    await expect(control).toBeInViewport({ ratio: 0.99, timeout: 500 });
  }).toPass({ timeout: 5000 });
  await expectPhoneFrame(page);
  await page.screenshot({ path: test.info().outputPath(name + '.png'), scale: 'css', animations: 'disabled' });
}

async function checkDraft(page: Page, prompt: Locator, start: Locator) {
  await expect.poll(() => prompt.evaluate(field => field.scrollHeight - field.clientHeight)).toBeLessThanOrEqual(1);
  const composer = page.locator('form').filter({ has: prompt });
  await composer.evaluate(el => el.scrollIntoView({ block: 'start' }));
  await expect(start).toBeInViewport({ ratio: 0.99 });
  await expectPhoneFrame(page);
  await page.screenshot({ path: test.info().outputPath('ready.png'), scale: 'css', animations: 'disabled' });
  await expect(prompt).toBeInViewport({ ratio: 0.99 });
  await prompt.fill(Array.from({ length: 24 }, () => draft).join('\n'));
  await expect.poll(() => prompt.evaluate(field => {
    field.scrollTop = field.scrollHeight;
    return field.scrollTop;
  })).toBeGreaterThan(0);
  await start.tap({ trial: true });
  await expect(start).toBeInViewport({ ratio: 0.99 });
}

for (const [width, height, theme, userAgent] of [[320, 700, 'dark', ANDROID], [390, 844, 'light', IPHONE], [600, 844, 'dark', ANDROID]] as const) {
  test.describe('Connect project at ' + String(width) + 'px ' + theme, () => {
    test.use({ signedIn: true, hasTouch: true, userAgent, reducedMotion: 'reduce', viewport: { width, height } });
    test('keep the first prompt while discovering and selecting a newly shared folder', async ({ page, context, watch }) => {
      await installDesktopShell(context, EVERY_STATE);
      await installCodeAnswers(context);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      const state = await emptyInventory(page);
      await page.goto('/code?new');
      const button = (name: string) => page.getByRole('button', { name, exact: true });
      const prompt = page.getByLabel('First prompt');
      const choose = button('Choose workspace');
      const start = button('Start thread');
      await expect(page.getByRole('heading', { name: 'Where should we work?' })).toBeVisible();
      if (width === 320) await page.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
      await prompt.fill(draft);
      await expect(start).toBeDisabled();
      await expect(page.getByLabel('Open saved project')).toHaveCount(0);
      await capture(page, 'empty', choose);
      const activate = (control: Locator) => width === 600 ? control.press('Enter') : control.tap();
      if (width === 390) await choose.tap();
      else await choose.press('Enter');
      const workspace = page.getByRole('dialog', { name: 'Choose workspace' });
      await expect(workspace.getByText(/No desktop is offering a folder/)).toBeVisible();
      await capture(page, 'workspace', button('Refresh targets'));
      await page.keyboard.press('Escape');
      await expect(workspace).toHaveCount(0);
      await expect(choose).toBeFocused();
      await expect(prompt).toHaveValue(draft);
      const reads = state.reads;
      state.available = true;
      await activate(button('Refresh projects'));
      const project = button('Choose project');
      await expect(project).toBeVisible();
      expect(state.reads).toBeGreaterThan(reads);
      await expect(choose).toHaveCount(0);
      await expect(start).toBeDisabled();
      await activate(project);
      const picker = page.getByRole('dialog', { name: 'Project & agent' });
      const folder = picker.getByRole('button', { name: /Storefront/ });
      await activate(folder);
      await expect(folder).toHaveAttribute('aria-pressed', 'true');
      const access = picker.getByLabel('Requested access');
      if (width === 600) await access.press('s');
      else await access.selectOption('ask');
      await expect(access).toHaveValue('ask');
      await activate(button('Done'));
      await expect(project).toHaveAccessibleDescription('Storefront');
      await expect(prompt).toHaveValue(draft);
      await expect(start).toBeEnabled();
      await checkDraft(page, prompt, start);
      expect(state.starts).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
  });
}
