import { expect, test, type Locator, type Page } from '@playwright/test';
import { installDesktopShell } from '../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../gallery/threads/scenario';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';

// Use the frameless desktop shell on every engine so the window buttons stay above the dialog.
test.use({ userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/145.0.0.0 Safari/537.36' });

const parent = '/work/notes';
const calls = (page: Page) => page.evaluate(() => Reflect.get(window, 'projectAttempts'));
const draft = 'Plan a release';

async function openDraft(page: Page, size: number): Promise<void> {
  await installDesktopShell(page.context(), EVERY_STATE);
  await (await installSyntheticHub(page.context())).signIn();
  await page.addInitScript(theme => localStorage.setItem('anima.theme', theme), size === 200 ? 'dark' : 'light');
  await page.goto(HUB_ORIGIN + '/code');
  await page.getByRole('button', { name: 'Toggle the thread list' }).press('Enter');
  await page.getByRole('button', { name: 'New thread', exact: true }).press('Enter');
  await page.getByRole('form', { name: 'Composer', exact: true }).getByRole('textbox').fill(draft);
  await page.evaluate(({ size, parent }) => {
    document.documentElement.style.fontSize = String(size) + '%';
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (name: string, args?: Record<string, unknown>) => Promise<unknown> };
    const invoke = shell.invoke;
    const attempts: unknown[] = [];
    Reflect.set(window, 'projectAttempts', attempts);
    shell.invoke = (name, args) => {
      const action = args?.['action'] as { call: string; name?: string; folder?: string } | undefined;
      if (name !== 'agent_runner_call' || !action) return invoke(name, args);
      if (action.call === 'folders') {
        attempts.push(action);
        return Promise.resolve({ outcome: 'folders', folder: parent, folders: [], more: false });
      }
      if (action.call !== 'create_project') return invoke(name, args);
      attempts.push(action);
      if (action.name === 'Existing') {
        return Promise.resolve({ outcome: 'refused', why: { refusal: 'cannot_create_project' } });
      }
      return Promise.resolve({ outcome: 'projects', projects: [{ name: 'Release', folder: parent + '/Release' }] });
    };
  }, { size, parent });
  await page.evaluate(() => document.fonts.ready);
}

async function checkActions(dialog: Locator): Promise<void> {
  const controls = await dialog.page().getByRole('group', { name: 'Window', exact: true }).boundingBox();
  const title = await dialog.getByRole('heading', { name: 'New project' }).boundingBox();
  if (!controls || !title) throw new Error('Missing window controls or dialog title');
  expect(title.y).toBeGreaterThanOrEqual(controls.y + controls.height);
  for (const button of ['Cancel', 'Create project']) {
    const action = dialog.getByRole('button', { name: button });
    await expect(action).toBeInViewport({ ratio: 1 });
    expect(await action.evaluate(node => {
      if (node.scrollWidth > node.clientWidth) return false;
      const box = node.getBoundingClientRect();
      return node.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2));
    })).toBe(true);
  }
}

// Firefox can finish scrolling to the submitted input after the refusal has taken focus.
// Repeat that ordering on every engine without waiting for a particular machine speed.
async function queueLocationScroll(location: Locator) {
  await location.evaluate(field => {
    const form = field.closest('form');
    if (!form?.parentElement) throw new Error('Missing project form');
    const scroller = form.parentElement;
    form.addEventListener('focusin', event => {
      if (!(event.target instanceof HTMLElement) || event.target.role !== 'alert') return;
      const alert = event.target;
      requestAnimationFrame(() => {
        field.scrollIntoView({ block: 'nearest' });
        Reflect.set(window, 'projectNoticeDisplaced', alert.getBoundingClientRect().bottom < scroller.getBoundingClientRect().top);
      });
    }, { once: true });
  });
}

for (const [width, size, delayed] of [[390, 100, false], [320, 200, false], [320, 200, true]] as const) {
  test('DS-10: cancel then retry New project by keyboard at ' + String(width) + 'px and ' + String(size) + '%' + (delayed ? ' after a delayed field scroll' : ''), async ({ page }, info) => {
    await page.setViewportSize({ width, height: 680 });
    await openDraft(page, size);
    const group = page.getByRole('group', { name: 'Project and computer' });
    const opener = group.getByRole('button', { name: 'New project' });
    const dialog = page.getByRole('dialog', { name: 'New project' });
    const name = dialog.getByRole('textbox', { name: 'Name' });
    const location = dialog.getByRole('textbox', { name: 'Location' });
    await opener.press('Enter');
    await expect(name).toBeFocused();
    await name.fill('Discard');
    await page.keyboard.press('Escape');
    await expect(dialog).toBeHidden();
    await expect(opener).toBeFocused();
    expect(await calls(page)).toEqual([]);
    await page.keyboard.press('Enter');
    await expect(name).toHaveValue('');
    await name.fill('Existing');
    await page.keyboard.press('Tab');
    await expect(location).toBeFocused();
    await location.fill('/alias');
    if (delayed) await queueLocationScroll(location);
    await page.keyboard.press('Enter');
    const alert = dialog.getByRole('alert').filter({ hasText: 'The project could not be created' });
    await expect(alert).toContainText('Check the location before retrying');
    await expect(dialog).toHaveCSS('opacity', '1');
    await expect(alert).toBeFocused();
    if (delayed) await expect.poll(() => page.evaluate(() => Reflect.get(window, 'projectNoticeDisplaced'))).toBe(true);
    await page.screenshot({ path: info.outputPath('refused.png'), animations: 'disabled', scale: 'css' });
    await checkActions(dialog);
    await expect(alert).toBeInViewport({ ratio: 1 });
    await expect(name).toHaveValue('Existing');
    await expect(location).toHaveValue('/alias');
    const attempt = (title: string) => [{ call: 'folders', folder: '/alias' },
      { call: 'create_project', name: title, folder: parent + '/' + title }];
    expect(await calls(page)).toEqual(attempt('Existing'));
    await page.keyboard.press('Tab');
    await expect(name).toBeFocused();
    await name.fill('Release');
    await page.keyboard.press('Enter');
    await expect(dialog).toBeHidden();
    await expect(group.getByRole('button', { name: 'Release' })).toHaveAttribute('title', parent + '/Release');
    await expect(page.getByRole('form', { name: 'Composer', exact: true }).getByRole('textbox')).toHaveText(draft);
    expect(await calls(page)).toEqual([...attempt('Existing'), ...attempt('Release')]);
    await page.screenshot({ path: info.outputPath('confirmed.png'), animations: 'disabled', scale: 'css' });
  });
}
