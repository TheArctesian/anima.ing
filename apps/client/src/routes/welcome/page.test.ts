// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import Page from './+page.svelte';

const mocks = vi.hoisted(() => ({ desktop: true, carried: vi.fn() }));

vi.mock('$app/paths', () => ({ resolve: (path: string) => path, asset: (path: string) => path }));
vi.mock('$lib/desktop/local-hub/shell', () => ({ localHubCarried: mocks.carried }));
vi.mock('$lib/platform/platform', async () => {
  const { BROWSER, DESKTOP_MAC } = await import('$lib/platform/answers.fixture');
  return { capabilities: () => (mocks.desktop ? DESKTOP_MAC : BROWSER) };
});

let app: ReturnType<typeof mount> | undefined;

function open(): HTMLElement {
  const target = document.createElement('div');
  document.body.append(target);
  app = mount(Page, { target });
  flushSync();
  return target;
}

beforeEach(() => {
  mocks.desktop = true;
  mocks.carried.mockReset().mockResolvedValue(true);
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.innerHTML = '';
});

const links = (target: HTMLElement) => [...target.querySelectorAll('a')].map((link) => [link.textContent, link.getAttribute('href')]);

it('FRN-001, NAV-009, HMD-022: the first screen lists every way to a hub, the account first and filled', async () => {
  const target = open();
  await Promise.resolve();
  flushSync();
  expect(target.querySelector('h1')?.textContent).toBe('Sign in to Anima.ing');
  expect(document.activeElement).toBe(target.querySelector('h1'));
  expect(links(target)).toEqual([
    ['Continue with Anima.ing account', '/welcome/hosted'],
    ['Continue with an invite', '/welcome/join'],
    ['Continue with a hub address', '/welcome/address'],
    ['Create a hub on this computer', '/welcome/create'],
    ['Sign up', '/welcome/hosted'],
  ]);
  expect(target.querySelectorAll('.primary')).toHaveLength(1);
  expect(target.querySelector('.primary')?.textContent).toBe('Continue with Anima.ing account');
});

it('FRN-001: a build that carries no hub programs does not offer to make a hub here', async () => {
  mocks.carried.mockResolvedValue(false);
  const target = open();
  await Promise.resolve();
  flushSync();
  expect(links(target).map(([text]) => text)).not.toContain('Create a hub on this computer');
});

it('CLI-001: in a browser only sign-in to this hub is offered, and one line says why the rest are missing', () => {
  mocks.desktop = false;
  const target = open();
  expect(links(target)).toEqual([['Sign in to this hub', '/sign-in']]);
  expect(target.querySelector('.primary')?.textContent).toBe('Sign in to this hub');
  expect(target.querySelector('.note')?.textContent).toBe('The Anima.ing account and invites need the Anima.ing app.');
  expect(mocks.carried).not.toHaveBeenCalled();
});
