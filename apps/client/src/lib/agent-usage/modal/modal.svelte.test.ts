// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import { DEFAULT_QUERY } from '../query';
import { fakeUsageHub, type FakeUsageHub } from '../agent-usage.fixture';
import AgentUsageModal from './AgentUsageModal.svelte';
import { usageDialog } from './dialog.svelte';

const mocks = vi.hoisted(() => ({ hub: undefined as unknown }));

vi.mock('$app/paths', () => ({ resolve: (path: string) => path }));
vi.mock('$lib/hub/context', () => ({ useHub: () => mocks.hub }));
vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

let app: ReturnType<typeof mount> | undefined;
let hub: FakeUsageHub;
let opener: HTMLButtonElement;

beforeEach(() => {
  installAnimations();
  hub = fakeUsageHub();
  mocks.hub = Object.assign(hub, { address: { origin: 'http://127.0.0.1:41001' } });
  localStorage.clear();
  usageDialog.hide();
  usageDialog.choose(DEFAULT_QUERY);
  opener = document.createElement('button');
  opener.textContent = 'Open usage';
  document.body.append(opener);
  app = mount(AgentUsageModal, { target: document.body });
  flushSync();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

async function opened(): Promise<void> {
  opener.focus();
  opener.click();
  usageDialog.show();
  flushSync();
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
}

const dialog = () => document.querySelector<HTMLElement>('[role="dialog"]');
const press = (key: string) => {
  (document.activeElement ?? document.body).dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true }));
  flushSync();
};
const tab = (label: string) => [...document.querySelectorAll<HTMLElement>('[role="tab"]')].find((each) => each.textContent.trim().startsWith(label));
const row = (name: string) => [...document.querySelectorAll('tbody tr')].find((each) => each.querySelector('th')?.textContent.includes(name));

it('AU-14: the dialog is closed until it is opened; then it is a modal dialog named Agent usage', async () => {
  expect(dialog()).toBeNull();
  await opened();
  const shown = dialog();
  expect(shown?.getAttribute('aria-modal')).toBe('true');
  expect(document.getElementById(shown?.getAttribute('aria-labelledby') ?? '')?.textContent).toBe('Agent usage');
  expect(document.body.textContent).toContain('By model');
});

it('AU-14: Escape closes the dialog and the focus goes back to what opened it', async () => {
  await opened();
  press('Escape');
  expect(usageDialog.open).toBe(false);
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
  expect(document.activeElement).toBe(opener);
});

it('AU-14: the close button and a press on the scrim close the dialog', async () => {
  await opened();
  document.querySelector<HTMLButtonElement>('button[aria-label="Close"]')?.click();
  flushSync();
  expect(usageDialog.open).toBe(false);
  await opened();
  document.querySelector('.frame')?.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true }));
  flushSync();
  expect(usageDialog.open).toBe(false);
});

it('AU-14: the header holds the title, Refresh and Close; the choices stand under the chart', async () => {
  await opened();
  const head = document.querySelector('.head');
  expect(head?.querySelector('[aria-label="Usage filters"]')).toBeNull();
  expect(head?.querySelector('button[aria-label="Refresh"]')).not.toBeNull();
  const filters = document.querySelector('[aria-label="Usage filters"]');
  const chart = document.querySelector('ol.days');
  expect(filters?.parentElement).toBe(chart?.closest('.plot') ?? null);
  expect(chart !== null && filters !== null && (chart.compareDocumentPosition(filters) & Node.DOCUMENT_POSITION_FOLLOWING) !== 0).toBe(true);
});

it('AU-14: Refresh reads the use again', async () => {
  await opened();
  const before = hub.asked.length;
  document.querySelector<HTMLButtonElement>('.head button[aria-label="Refresh"]')?.click();
  flushSync();
  expect(hub.asked.length).toBe(before + 1);
});

it('AU-14: closing keeps the last choices; a link that names choices replaces them', async () => {
  await opened();
  document.querySelector<HTMLElement>('[role="radio"][data-value="90"]')?.click();
  flushSync();
  press('Escape');
  await opened();
  expect(document.querySelector<HTMLElement>('[role="radio"][data-value="90"]')?.getAttribute('aria-checked')).toBe('true');
  press('Escape');
  usageDialog.show({ ...DEFAULT_QUERY, count: 'tokens' });
  flushSync();
  expect(document.querySelector<HTMLElement>('[role="radio"][data-value="tokens"]')?.getAttribute('aria-checked')).toBe('true');
});

it('MET-032: the dialog listens for the charge of the batteries only while it is open', async () => {
  expect(hub.listening).toBe(0);
  await opened();
  expect(hub.listening).toBe(1);
  press('Escape');
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
  expect(hub.listening).toBe(0);
});

it('AU-14: the use is split in the tabs Model, Device and Repository; the list of sessions is not a section', async () => {
  await opened();
  expect([...document.querySelectorAll('[role="tab"]')].map((each) => each.textContent.trim().replace(/\d+$/, ''))).toEqual(['Model', 'Device', 'Repository']);
  expect(document.querySelector('table caption')?.textContent).toBe('By model');
  expect(document.querySelector('thead th')?.textContent.trim()).toBe('Model');
  expect(document.body.textContent).not.toContain('By program and model');
  expect(document.body.textContent).not.toContain('Recent: used in the last 30 minutes');
  tab('Repository')?.click();
  flushSync();
  expect(document.querySelector('table caption')?.textContent).toBe('By repository');
  expect([...document.querySelectorAll('tbody th')].map((each) => each.textContent.replace(/\s+/g, ' ').trim())[0]).toContain('All repositories');
});

it('AU-14: a repository line limits the page to its repository, and the first line gives all again', async () => {
  await opened();
  tab('Repository')?.click();
  flushSync();
  row('acme/blog')?.querySelector<HTMLButtonElement>('th button')?.click();
  flushSync();
  expect(usageDialog.query.repository).toBe('github.com/acme/blog');
  row('All repositories')?.querySelector<HTMLButtonElement>('th button')?.click();
  flushSync();
  expect(usageDialog.query.repository).toBeNull();
});

it('AU-14: a device line limits the page to its device', async () => {
  await opened();
  tab('Device')?.click();
  flushSync();
  row('mac-mini')?.querySelector<HTMLButtonElement>('th button')?.click();
  flushSync();
  expect(usageDialog.query.device).toBe('d-mac');
});

it('AIS-025: the count of a line opens its sessions in a tip; Escape closes the tip first and the dialog next', async () => {
  await opened();
  const count = row('claude-opus-4')?.querySelector<HTMLButtonElement>('button.count');
  expect(count?.getAttribute('aria-expanded')).toBe('false');
  count?.focus();
  count?.click();
  flushSync();
  const tip = document.querySelector('[data-row-sessions]');
  expect(count?.getAttribute('aria-expanded')).toBe('true');
  expect(tip?.textContent).toContain('Sessions of Claude Code claude-opus-4');
  expect(tip?.textContent).toContain('acme/anima');
  expect(tip?.textContent).not.toContain('gpt-5-codex');
  press('Escape');
  expect(count?.getAttribute('aria-expanded')).toBe('false');
  expect(usageDialog.open).toBe(true);
  press('Escape');
  expect(usageDialog.open).toBe(false);
});

it('AIS-025: the pointer over a line shows its sessions, by device and by repository too', async () => {
  await opened();
  tab('Repository')?.click();
  flushSync();
  row('acme/blog')?.dispatchEvent(new PointerEvent('pointerenter', { pointerType: 'mouse' }));
  flushSync();
  const tip = document.querySelector('[data-row-sessions]');
  expect(tip?.textContent).toContain('gpt-5-codex');
  expect(tip?.textContent).not.toContain('claude-opus-4');
});
