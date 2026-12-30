// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import DeleteAccount from './DeleteAccount.svelte';
import PolicyRows from './PolicyRows.svelte';

const shell = vi.hoisted(() => ({ invoke: vi.fn() }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: shell.invoke, isTauri: () => true }));

const refused = () =>
  Promise.resolve().then(() => {
    throw { code: 'refused' };
  });

let app: ReturnType<typeof mount> | undefined;

function show(component: typeof DeleteAccount | typeof PolicyRows): HTMLElement {
  const target = document.createElement('div');
  document.body.append(target);
  app = mount(component, { target });
  flushSync();
  return target;
}

async function press(target: HTMLElement, name: string): Promise<void> {
  const button = [...target.querySelectorAll('button')].find((each) => (each.getAttribute('aria-label') ?? each.textContent.trim()) === name);
  if (button === undefined) throw new Error(`no button ${name}`);
  button.click();
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
}

beforeEach(() => {
  shell.invoke.mockReset();
});
afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.innerHTML = '';
});

it('R-701: Delete account asks the shell for the delete page and gives it no address', async () => {
  shell.invoke.mockResolvedValue(null);
  const target = show(DeleteAccount);
  await press(target, 'Delete account');
  expect(shell.invoke).toHaveBeenCalledExactlyOnceWith('cloud_account_delete_page', undefined);
  expect(target.querySelector('[role="alert"]')).toBeNull();
});

it('R-701: a page that did not open is told, and the button works again', async () => {
  shell.invoke.mockImplementation(refused);
  const target = show(DeleteAccount);
  await press(target, 'Delete account');
  expect(target.querySelector('[role="alert"]')?.textContent).toBe('The account page did not open. Try again.');
  await press(target, 'Delete account');
  expect(shell.invoke).toHaveBeenCalledTimes(2);
});

it('M3-11: the privacy policy and support open in the browser of the phone', async () => {
  shell.invoke.mockResolvedValue(null);
  const target = show(PolicyRows);
  await press(target, 'Open Privacy policy');
  await press(target, 'Open Support');
  expect(shell.invoke.mock.calls).toEqual([
    ['system_browser_open', { url: 'https://www.anima.ing/privacy' }],
    ['system_browser_open', { url: 'https://www.anima.ing/support' }],
  ]);
});

it('M3-11: when the browser does not open, the row gives the address to visit', async () => {
  shell.invoke.mockImplementation(refused);
  const target = show(PolicyRows);
  await press(target, 'Open Privacy policy');
  expect(target.querySelector('[role="alert"]')?.textContent).toContain('https://www.anima.ing/privacy');
});
