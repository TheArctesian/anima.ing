// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { BROWSER, DESKTOP_MAC } from '$lib/platform/answers.fixture';
import type { Capabilities } from '$lib/platform/platform';
import Page from '../../../routes/settings/+page.svelte';

const platform = vi.hoisted(() => ({ answers: undefined as Capabilities | undefined }));
vi.mock('$lib/platform/platform', () => ({ capabilities: () => platform.answers }));
vi.mock('$lib/access/SignOutRow.svelte', async () => ({ default: (await vi.importActual<{ default: unknown }>('./RowStub.svelte')).default }));
vi.mock('$lib/updates/UpdatesRow.svelte', async () => ({ default: (await vi.importActual<{ default: unknown }>('./RowStub.svelte')).default }));
vi.mock('$lib/updates/CommandLineRow.svelte', async () => ({ default: (await vi.importActual<{ default: unknown }>('./RowStub.svelte')).default }));
vi.mock('$lib/process-log/LogFolderRow.svelte', async () => ({ default: (await vi.importActual<{ default: unknown }>('./LogRowStub.svelte')).default }));
vi.mock('$lib/extensions/ExtensionsSection.svelte', () => ({ default: () => undefined }));
vi.mock('$lib/integrations/IntegrationsSection.svelte', () => ({ default: () => undefined }));
vi.mock('$lib/builds/BuildsRow.svelte', async () => ({ default: (await vi.importActual<{ default: unknown }>('./RowStub.svelte')).default }));
vi.mock('$lib/hub/context', async () => {
  const { fakeHub } = await import('$lib/access/access.fixture');
  return { useHub: () => fakeHub({}).hub };
});

let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  document.body.innerHTML = '';
});

it('UPD-006, BLD-020: the browser shows no Updates, log folder or Builds row', () => {
  platform.answers = BROWSER;
  app = mount(Page, { target: document.body });
  flushSync();
  expect(document.querySelectorAll('[data-stub]')).toHaveLength(1);
});

it('UPD-006, INS-006, LOG-008, BLD-020: the desktop app shows the Updates, command line, log folder and Builds rows after Sign out', () => {
  platform.answers = DESKTOP_MAC;
  app = mount(Page, { target: document.body });
  flushSync();
  expect(document.querySelectorAll('[data-stub]')).toHaveLength(5);
});

it('INS-006: a client that puts its command line on the PATH shows that row under the Updates heading', () => {
  platform.answers = { ...BROWSER, commandLine: true };
  app = mount(Page, { target: document.body });
  flushSync();
  expect(document.querySelectorAll('[data-stub]')).toHaveLength(2);
  expect(document.querySelector('#settings-updates')).not.toBeNull();
});

it('UPD-006: a client that updates itself but keeps no process log shows the Updates row alone', () => {
  platform.answers = { ...BROWSER, updates: true };
  app = mount(Page, { target: document.body });
  flushSync();
  expect(document.querySelectorAll('[data-stub]')).toHaveLength(2);
  expect(document.querySelector('[data-log-row]')).toBeNull();
});

it('LOG-008: a client that keeps a process log but does not update itself shows the log folder row alone', () => {
  platform.answers = { ...BROWSER, processLog: true };
  app = mount(Page, { target: document.body });
  flushSync();
  expect(document.querySelectorAll('[data-stub]')).toHaveLength(2);
  expect(document.querySelector('[data-log-row]')).not.toBeNull();
});

it('BLD-020: a client that builds releases shows the Builds row under the Updates heading', () => {
  platform.answers = { ...BROWSER, builds: true };
  app = mount(Page, { target: document.body });
  flushSync();
  expect(document.querySelectorAll('[data-stub]')).toHaveLength(2);
  expect(document.querySelector('#settings-updates')).not.toBeNull();
  expect(document.querySelector('[data-log-row]')).toBeNull();
});

function selectSection(id: string) {
  const link = document.querySelector<HTMLAnchorElement>(`nav a[href="#${id}"]`);
  if (!link) throw new Error(`Missing Settings link for ${id}`);
  link.click();
  flushSync();
  expect(link.getAttribute('aria-current')).toBe('page');
}

it('INS-006, LOG-008: opening App and tools puts the command line before the log and preserves both across panel switches', () => {
  platform.answers = { ...BROWSER, commandLine: true, processLog: true };
  const push = vi.spyOn(history, 'pushState').mockImplementation(() => undefined);
  try {
    app = mount(Page, { target: document.body });
    flushSync();
    const section = document.querySelector('[data-section="settings-updates"]');
    if (!section) throw new Error('Missing App and tools section');
    const rows = section.querySelectorAll('[data-stub]');
    expect(rows).toHaveLength(2);
    expect(rows[0]?.hasAttribute('data-log-row')).toBe(false);
    expect(rows[1]?.hasAttribute('data-log-row')).toBe(true);
    expect(section.closest('[hidden]')).not.toBeNull();
    selectSection('settings-updates');
    expect(section.closest('[hidden]')).toBeNull();
    expect(push).toHaveBeenCalledWith(history.state, '', '#settings-updates');
    selectSection('settings-account');
    expect(section.closest('[hidden]')).not.toBeNull();
    selectSection('settings-updates');
    expect(document.querySelector('[data-section="settings-updates"]')).toBe(section);
    expect(section.closest('[hidden]')).toBeNull();
    const reopened = section.querySelectorAll('[data-stub]');
    expect(reopened).toHaveLength(2);
    expect(reopened[0]).toBe(rows[0]);
    expect(reopened[1]).toBe(rows[1]);
  } finally {
    push.mockRestore();
  }
});

it('LOG-008, BLD-020: a client with logs and builds alone keeps the log first and Sign out in Account', () => {
  platform.answers = { ...BROWSER, processLog: true, builds: true };
  app = mount(Page, { target: document.body });
  flushSync();
  const rows = document.querySelectorAll('[data-section="settings-updates"] [data-stub]');
  expect(rows).toHaveLength(2);
  expect(rows[0]?.hasAttribute('data-log-row')).toBe(true);
  expect(rows[1]?.hasAttribute('data-log-row')).toBe(false);
  expect(document.querySelectorAll('[data-section="settings-account"] [data-stub]')).toHaveLength(1);
  expect(document.querySelector('[data-section="settings-account"] [data-log-row]')).toBeNull();
});
