import { expect, type Locator, type Page, type TestInfo } from '@playwright/test';
import { IDS } from '../../gallery/threads/scenario';

async function changedSettings(page: Page, changed: string[]) {
  await page.evaluate(settings => {
    interface Action { call: string; git: string; thread: string; repository: string }
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (name: string, args?: { action?: Action }) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    const reads: Action[] = [];
    Reflect.set(window, 'settingsReads', reads);
    shell.invoke = (name, args) => {
      const action = args?.action;
      if (name !== 'agent_runner_call' || action?.call !== 'git_v2') return invoke(name, args);
      reads.push(action);
      if (action.git !== 'status') return Promise.reject(new Error('Unexpected Git action during settings review'));
      return Promise.resolve({
        outcome: 'git', result: 'status', is_default_branch: false, changed: settings,
        ...(reads.length === 2 ? { accept: 'a'.repeat(64) } : {}),
      });
    };
  }, changed);
  return () => page.evaluate(() => Reflect.get(window, 'settingsReads') as unknown[]);
}

async function expectFocusRing(control: Locator) {
  await expect(control).toBeFocused();
  await expect(control).toBeInViewport({ ratio: 1 });
  await expect.poll(() => control.evaluate(node => {
    const swatch = document.createElement('span');
    swatch.hidden = true;
    swatch.style.color = 'var(--focus-ring)';
    node.append(swatch);
    const expected = getComputedStyle(swatch).color;
    swatch.remove();
    const style = getComputedStyle(node);
    return node.matches(':focus-visible') && style.outlineStyle === 'solid' && parseFloat(style.outlineWidth) > 0
      && style.outlineColor === expected;
  })).toBe(true);
}

export async function reviewSettings(page: Page, panel: Locator, info: TestInfo): Promise<void> {
  const settings = ['user.email = reviewer@example.invalid', 'remote.origin.url = https://example.invalid/project', 'core.hooksPath = .hooks'];
  const requests = await changedSettings(page, settings);
  const opener = panel.getByRole('button', { name: 'Review for commit' });
  const dialog = page.getByRole('dialog', { name: 'Review Git settings' });
  const cancel = dialog.getByRole('button', { name: 'Cancel' });
  const accept = dialog.getByRole('button', { name: 'Accept settings' });
  // Traverse from Refresh so Firefox enters keyboard focus mode. macOS WebKit needs Option for buttons.
  const option = process.platform === 'darwin' && page.context().browser()?.browserType().name() === 'webkit';
  await opener.focus();
  await page.keyboard.press(option ? 'Alt+Shift+Tab' : 'Shift+Tab');
  await expect(panel.getByRole('button', { name: 'Refresh diff' })).toBeFocused();
  await page.keyboard.press(option ? 'Alt+Tab' : 'Tab');
  await expect(opener).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(dialog.getByRole('listitem')).toHaveText(settings);
  await expectFocusRing(cancel);
  const guidance = dialog.getByText('Anima could not verify these settings. Cancel and review them again before committing.');
  await expect(guidance).toBeVisible();
  await expect(accept).toBeDisabled();
  await expect(cancel).toBeEnabled();
  await page.keyboard.press('Tab');
  await expectFocusRing(cancel);
  await page.screenshot({ path: info.outputPath('missing-digest.png'), scale: 'css', animations: 'disabled' });
  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();
  await expect(opener).toBeFocused();

  await page.keyboard.press('Enter');
  await expectFocusRing(cancel);
  await expect(guidance).toHaveCount(0);
  await expect(accept).toBeEnabled();
  await page.keyboard.press('Tab');
  await expectFocusRing(accept);
  await page.screenshot({ path: info.outputPath('review-settings.png'), scale: 'css', animations: 'disabled' });
  await page.keyboard.press('Shift+Tab');
  await expectFocusRing(cancel);
  await page.keyboard.press('Enter');
  await expect(dialog).toBeHidden();
  await expect(opener).toBeFocused();
  const status = { call: 'git_v2', git: 'status', repository: 'anima', thread: IDS.talked };
  expect(await requests()).toEqual([status, status]);
}
