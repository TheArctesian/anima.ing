import { expect, test, type Locator, type Page } from '@playwright/test';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../../synthetic/access';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';

test.use({ hasTouch: true, reducedMotion: 'reduce' });

async function openDraft(page: Page, size: number) {
  await installDesktopShell(page.context(), { ...EVERY_STATE, disk: { '/work/notes': [] } });
  await (await installSyntheticHub(page.context())).signIn();
  await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), size === 200 ? 'dark' : 'light');
  await page.goto(HUB_ORIGIN + '/code');
  await page.getByRole('button', { name: 'Toggle the thread list' }).tap();
  await page.getByRole('button', { name: 'New thread', exact: true }).tap();
  const form = page.getByRole('form', { name: 'Composer', exact: true });
  await expect(form.getByRole('textbox')).toBeVisible();
  await page.evaluate(async percent => {
    document.documentElement.style.fontSize = String(percent) + '%';
    await document.fonts.ready;
  }, size);
  return form;
}

// Locator.tap can scroll the action first. Check the original target and both edges above the navigation.
async function reachable(button: Locator) {
  await expect.poll(() => button.evaluate(element => {
    const rect = element.getBoundingClientRect();
    const edge = document.getElementById('main-nav')?.getBoundingClientRect().top ?? 0;
    const hit = [0.15, 0.5, 0.85].every(y =>
      element.contains(document.elementFromPoint(rect.left + rect.width / 2, rect.top + rect.height * y)));
    if (hit && rect.width >= 44 && rect.height >= 44 && rect.left >= 0 && rect.right <= innerWidth &&
      rect.top >= 0 && rect.bottom <= Math.min(edge, innerHeight) + 0.5) return 'reachable';
    return { name: element.getAttribute('aria-label'), edge, bounds: rect.toJSON(), hit };
  }), { timeout: 2500, message: button.toString() }).toBe('reachable');
}

async function checkActions(form: Locator) {
  const send = form.getByRole('button', { name: 'Submit message', exact: true });
  const model = form.getByRole('button', { name: /Claude Code default/ });
  await expect(send).toBeEnabled();
  await expect(model).toBeEnabled();
  for (const button of await form.getByRole('button').all()) await reachable(button);
  return { send, model };
}

for (const [width, height, size] of [[320, 680, 100], [390, 844, 100], [320, 680, 200], [390, 844, 200]] as const) {
  test(`DS-10: reach Code draft actions at ${width}px and ${size}% without scrolling the screen`, async ({ page }, info) => {
    await page.setViewportSize({ width, height });
    const form = await openDraft(page, size);
    const group = page.getByRole('group', { name: 'Project and computer' });
    await page.screenshot({ path: info.outputPath('empty.png') });
    await reachable(group.getByRole('button', { name: 'New project' }));
    const editor = form.getByRole('textbox');
    await editor.fill('Review the latest changes and summarise the risks.');
    const { model } = await checkActions(form);
    await page.screenshot({ path: info.outputPath('draft.png'), animations: 'disabled' });
    await model.tap();
    await expect(page.getByRole('dialog', { name: 'Model' })).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(editor).toContainText('summarise the risks');
  });
}

test.describe('Frameless Code draft after project creation', () => {
  test.use({ userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36' });

  test('DS-10: Submit and Model stay above navigation at 320px and 200%', async ({ page }, info) => {
    await page.setViewportSize({ width: 320, height: 680 });
    const form = await openDraft(page, 200);
    await form.getByRole('textbox').fill('Plan a release');
    await page.evaluate(() => {
      const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (name: string, args?: Record<string, unknown>) => Promise<unknown> };
      const invoke = shell.invoke;
      shell.invoke = (name, args) => {
        const action = args?.['action'] as { call: string; folder?: string } | undefined;
        if (name === 'agent_runner_call' && action?.call === 'create_project') {
          return Promise.resolve({ outcome: 'projects', projects: [{ name: 'Release', folder: action.folder }] });
        }
        if (name === 'agent_runner_call' && action?.call === 'start') Reflect.set(window, 'draftStart', action);
        return invoke(name, args);
      };
    });
    const group = page.getByRole('group', { name: 'Project and computer' });
    await group.getByRole('button', { name: 'New project' }).press('Enter');
    const dialog = page.getByRole('dialog', { name: 'New project' });
    await dialog.getByRole('textbox', { name: 'Name' }).fill('Release');
    await dialog.getByRole('textbox', { name: 'Location' }).fill('/work/notes');
    await page.keyboard.press('Enter');
    await expect(dialog).toBeHidden();
    await expect(group.getByRole('button', { name: 'Release' })).toHaveAttribute('title', '/work/notes/Release');
    await expect(form.getByRole('textbox')).toHaveText('Plan a release');
    const { send } = await checkActions(form);
    await page.screenshot({ path: info.outputPath('confirmed.png'), animations: 'disabled', scale: 'css' });
    await send.tap();
    await expect.poll(() => page.evaluate(() => Reflect.get(window, 'draftStart'))).toMatchObject({ folder: '/work/notes/Release', prompt: 'Plan a release' });
  });
});
