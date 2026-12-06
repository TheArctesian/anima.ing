import { expect, type Page } from '@playwright/test';

export async function openSecondaryTerminal(page: Page, thread: string, root: string): Promise<void> {
  await page.evaluate(({ thread, root }) => {
    interface Request {
      readonly call: string;
      readonly thread?: string;
      readonly read?: string;
      readonly terminal?: { readonly kind: string; readonly thread?: string };
    }
    const shell = Reflect.get(window, '__TAURI_INTERNALS__') as { invoke: (command: string, args?: { action?: Request }) => Promise<unknown> };
    const before = shell.invoke;
    shell.invoke = (command, args) => {
      const action = args?.action;
      if (command !== 'agent_runner_call' || action === undefined) return before(command, args);
      if (action.call === 'workspace_repository' && action.thread === thread && action.read === 'list') {
        return Promise.resolve({ outcome: 'workspace_repositories', repositories: [{ name: 'primary', folder: root }, { name: 'docs', folder: '/workspace/fixture/docs' }] });
      }
      if (action.call === 'local_terminal' && action.terminal?.kind === 'repository' && action.terminal.thread === thread) {
        return Promise.resolve({ outcome: 'local_terminal', terminal: { kind: 'sessions', sessions: [] } });
      }
      return before(command, args);
    };
  }, { thread, root });
  await page.getByRole('button', { name: 'Toggle terminal drawer' }).press('Enter');
  const choice = page.getByRole('combobox', { name: 'Terminal repository' });
  await choice.selectOption('docs');
  await expect(choice).toHaveValue('docs');
}
