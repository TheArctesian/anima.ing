import type { Locator, Page } from '@playwright/test';
import { expect, test } from '../../../test-hub';
import { ON_TITLE } from '../../../gallery/code-shell/draft';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE, IDS } from '../../../gallery/threads/scenario';

test.use({ signedIn: true, viewport: { width: 1440, height: 900 }, reducedMotion: 'reduce' });

async function openWorktree(page: Page, theme: string) {
  const workspace = { kind: 'worktree', top: '/Users/you/anima', branch: 'feature/preview' };
  const running = EVERY_STATE.running.map(row => row['id'] === IDS.talked
    ? { ...row, workspace, local_terminal_capable: true } : row);
  await installDesktopShell(page.context(), { ...EVERY_STATE, running });
  await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
  await page.goto('/code');
  const inbox = page.getByRole('complementary', { name: 'Threads of this computer' });
  await inbox.getByRole('button', { name: /Why does the gates run stop at limits/u }).first().click(ON_TITLE);
  await page.mouse.move(1, 1);
  await page.evaluate(() => {
    interface Request { thread: string; kind: string }
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as {
      invoke: (name: string, args?: { action?: { call: string; terminal: Request } }) => Promise<unknown>;
    };
    const invoke = shell.invoke;
    const calls: Request[] = [];
    Reflect.set(window, 'panelRequests', calls);
    shell.invoke = (name, args) => {
      if (name === 'system_browser_open') {
        calls.push({ thread: '', kind: name });
        return Promise.reject(new Error('Unexpected external navigation'));
      }
      const action = args?.action;
      if (name !== 'agent_runner_call' || action?.call !== 'local_terminal') return invoke(name, args);
      calls.push(action.terminal);
      if (action.terminal.kind !== 'list_sessions') return Promise.reject(new Error('Unexpected terminal command'));
      const sessions = [1, 2, 3, 4].map(n => '12345678-1234-4000-8000-00000000000' + String(n));
      return Promise.resolve({ outcome: 'local_terminal', terminal: { kind: 'sessions', sessions } });
    };
  });
}

async function terminalPanel(page: Page) {
  const toggle = page.getByRole('button', { name: 'Toggle terminal drawer' });
  await toggle.press('Enter');
  await expect(toggle).toHaveAttribute('aria-pressed', 'true');
  const panel = page.getByRole('tabpanel', { name: 'Terminal', exact: true });
  const session = panel.getByRole('combobox', { name: 'Terminal session' });
  await expect(session).toHaveValue('');
  await expect(session.locator('option')).toHaveText([
    'Default terminal', 'Terminal 00000001', 'Terminal 00000002', 'Terminal 00000003', 'Terminal 00000004',
  ]);
  await expect(panel.getByRole('button', { name: 'New terminal' })).toBeDisabled();
  await expect(panel.getByRole('button', { name: 'Split terminal' })).toBeEnabled();
  const drawer = panel.getByRole('region', { name: 'Worktree terminal' });
  await expect(drawer.getByRole('button', { name: 'Open terminal' })).toBeInViewport({ ratio: 1 });
  await expect(drawer.getByRole('button', { name: 'Close terminal' })).toHaveCount(0);
  return panel;
}

async function resize(panel: Locator) {
  const edge = panel.page().getByRole('separator', { name: 'Resize the panel' });
  const width = () => panel.evaluate(node => Math.round(node.getBoundingClientRect().width));
  await expect(edge).toHaveAttribute('aria-orientation', 'vertical');
  await expect(edge).toHaveAttribute('aria-valuemin', '360');
  await expect.poll(async () => Number(await edge.getAttribute('aria-valuemax'))).toBeGreaterThan(376);
  const max = Number(await edge.getAttribute('aria-valuemax'));
  await edge.press('Home');
  await expect(edge).toHaveAttribute('aria-valuenow', String(max));
  await expect.poll(width).toBe(max);
  await edge.press('End');
  await expect(edge).toHaveAttribute('aria-valuenow', '360');
  await expect.poll(width).toBe(360);
  await edge.press('ArrowRight');
  await expect(edge).toHaveAttribute('aria-valuenow', '360');
  await edge.press('ArrowLeft');
  await expect(edge).toHaveAttribute('aria-valuenow', '376');
  await expect.poll(width).toBe(376);
  await expect(edge).toBeFocused();
  await expect.poll(() => edge.evaluate(node => {
    const probe = document.createElement('span');
    probe.hidden = true;
    probe.style.backgroundColor = 'var(--accent)';
    node.append(probe);
    const expected = getComputedStyle(probe).backgroundColor;
    probe.remove();
    return node.matches(':focus-visible') && getComputedStyle(node, '::after').backgroundColor === expected;
  })).toBe(true);
}

async function ring(control: Locator) {
  await expect(control).toBeFocused();
  await expect(control).toBeInViewport({ ratio: 1 });
  await expect(control).toHaveCSS('outline-style', 'solid');
  await expect(control).not.toHaveCSS('outline-width', '0px');
}

for (const theme of ['light', 'dark']) {
  test('Resize the worktree terminal and recover a local preview draft in ' + theme, async ({ page, browserName, watch }, info) => {
    await openWorktree(page, theme);
    const panel = await terminalPanel(page);
    const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    const tabs = page.getByRole('tablist', { name: 'Workspace panel' });
    const terminal = tabs.getByRole('tab', { name: 'Terminal' });
    const browser = tabs.getByRole('tab', { name: 'Browser' });
    // Enter the separator through keyboard navigation so Firefox uses focus-visible.
    await terminal.focus();
    await page.keyboard.press('Shift+' + tab);
    await expect(page.getByRole('separator', { name: 'Resize the panel' })).toBeFocused();
    await resize(panel);
    await page.keyboard.press(tab);
    await ring(terminal);
    await page.screenshot({ path: info.outputPath('terminal.png'), scale: 'css', animations: 'disabled' });
    await page.keyboard.press('ArrowRight');
    await ring(browser);
    await expect(panel).toBeHidden();
    const preview = page.getByRole('region', { name: 'Local preview' });
    const port = preview.getByRole('textbox', { name: 'Port' });
    const open = preview.getByRole('button', { name: 'Open in browser' });
    const warning = preview.getByRole('alert');
    await page.keyboard.press(tab);
    await ring(port);
    await port.fill('65536');
    await page.keyboard.press('Enter');
    await expect(port).toHaveAttribute('aria-invalid', 'true');
    await expect(warning).toHaveText('Enter a port from 1 to 65535 using digits only.');
    await expect(warning).toBeInViewport({ ratio: 1 });
    await expect(port).toHaveAccessibleDescription(/Enter a port from 1 to 65535/u);
    await ring(port);
    await page.screenshot({ path: info.outputPath('invalid-port.png'), scale: 'css', animations: 'disabled' });

    await port.fill('5173');
    await expect(warning).toHaveCount(0);
    await expect(port).toHaveAttribute('aria-invalid', 'false');
    await browser.press('ArrowLeft');
    await ring(terminal);
    await expect(preview).toBeHidden();
    await expect(panel.getByRole('combobox', { name: 'Terminal session' })).toHaveValue('');
    await page.keyboard.press('ArrowRight');
    await ring(browser);
    await expect(port).toHaveValue('5173');
    await expect(preview.getByText('http://127.0.0.1:5173/', { exact: true })).toBeInViewport({ ratio: 1 });
    await page.keyboard.press(tab);
    await ring(port);
    await page.keyboard.press(tab);
    await ring(open);
    await page.screenshot({ path: info.outputPath('retained-port.png'), scale: 'css', animations: 'disabled' });
    expect(await page.evaluate(() => Reflect.get(window, 'panelRequests') as unknown[])).toEqual([
      { kind: 'list_sessions', thread: IDS.talked },
    ]);
    expect(watch.pageErrors).toEqual([]);
  });
}
