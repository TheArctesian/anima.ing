import { expect, test } from '../../../../test-hub';
import { HUB_ORIGIN } from '../../../../synthetic/access';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';

test.use({
  signedIn: true, hasTouch: true, reducedMotion: 'reduce',
  userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Mobile/15E148',
});

test('DS-14: refreshing the phone runtime list keeps keyboard focus and the unsent prompt', async ({ page, context, watch }, info) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
  let reads = 0;
  let release!: () => void;
  const response = new Promise<void>(resolve => { release = resolve; });
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query } = route.request().postDataJSON() as { query: string };
    if (!query.includes('MobileRemoteModels')) return route.fallback();
    const attempt = ++reads;
    if (attempt > 1) await response;
    const models = attempt === 1 ? [] : ['@ollama/reviewer'];
    return route.fulfill({ json: { data: { agentThreadLocalModels: models } } });
  });
  await page.goto('/code');
  const action = (name: string) => page.getByRole('button', { name, exact: true });
  await action('New thread').tap();
  await action('Choose project').tap();
  await page.getByRole('button', { name: /srv\/work\/anima/ }).tap();
  await page.getByLabel('Requested access').selectOption('ask');
  await action('Done').tap();
  const prompt = page.getByLabel('First prompt');
  await prompt.fill('Keep my draft');
  await page.locator('summary').filter({ hasText: /^Model ·/ }).tap();
  await action('Ollama').tap();
  await expect(page.getByText(/No models shared/)).toBeVisible();
  const refresh = action('Refresh models');
  await refresh.focus();
  await page.keyboard.press('Enter');
  try {
    await expect(page.getByText('Checking shared models…')).toBeVisible();
    await expect(refresh).toBeDisabled();
    await expect(refresh).toBeFocused();
    await page.keyboard.press('Enter');
  } finally {
    release();
  }
  await expect(action('reviewer')).toBeVisible();
  await expect(refresh).toBeEnabled();
  await expect(refresh).toBeFocused();
  await expect(prompt).toHaveValue('Keep my draft');
  expect(reads).toBe(2);
  await page.screenshot({ path: info.outputPath('refreshed.png'), scale: 'css' });
  const previous = info.project.name === 'webkit' && process.platform === 'darwin' ? 'Shift+Alt+Tab' : 'Shift+Tab';
  await page.keyboard.press(previous);
  await expect(action('reviewer')).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(page.getByLabel('Installed model ID')).toHaveValue('reviewer');
  await expect(prompt).toHaveValue('Keep my draft');
  expect(watch.pageErrors).toEqual([]);
});
