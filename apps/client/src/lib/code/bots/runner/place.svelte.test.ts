// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { expect, it, vi } from 'vitest';
import { useScreen } from '../../screen.fixture';
import type { BotsApi, HubRunner, SignInSource } from '../api';
import { NOW } from '../bots.fixture';
import { BotsState } from '../bots.svelte';
import AgentSignIn from './AgentSignIn.svelte';
import HubPlace from './HubPlace.svelte';
import { HubSignIns } from './sign-ins.svelte';

vi.mock('motion', async (original) => (await import('../../screen.fixture')).fakeMotion(original));

const workspace = $state({ active: true });
vi.mock('$lib/page/workspace/context', () => ({ usePage: () => workspace }));

const showScreen = useScreen();

const RUNNER: HubRunner = { state: 'READY', version: '0.9.0', slots: 2, activeRuns: 0, memoryMib: 8192, processors: 4, seenAt: null, egress: 'RESTRICTED', programs: [] };

function source(deviceId: string, copy: SignInSource['copy']): SignInSource {
  return { deviceId, program: 'claude_code', state: 'SIGNED_IN', copy, reportedAt: '2026-12-08T07:00:00Z' };
}

function botsWith(api: Partial<BotsApi>): BotsState {
  const bots = new BotsState({
    bots: () => Promise.resolve({ ok: true, value: { bots: [], nodes: new Map() } }),
    runner: () => Promise.resolve({ ok: true, value: RUNNER }),
    signIns: () => Promise.resolve({ ok: true, value: [] }),
    ...api,
  } as BotsApi, () => NOW, 'UTC');
  bots.nodes = new Map([['d-1', 'studio-mac'], ['d-2', 'build-box']]);
  return bots;
}

function show(api: Partial<BotsApi>): void {
  const bots = botsWith(api);
  const signIns = new HubSignIns(bots);
  void signIns.load();
  showScreen(AgentSignIn, { bots, signIns, program: 'claude_code' as const });
}

function rows(): HTMLLIElement[] {
  return [...document.querySelectorAll<HTMLLIElement>('li')];
}

it('TH207: the hub with no copy offers each node; a node that cannot give one is grey with its sentence', async () => {
  const sources = vi.fn(() => Promise.resolve({ ok: true as const, value: [source('d-1', 'UNSUPPORTED'), source('d-2', 'PERMITTED')] }));
  show({ sources });
  await vi.waitFor(() => expect(rows()).toHaveLength(2));
  expect(sources).toHaveBeenCalledWith('claude_code');
  const [first, second] = rows();
  expect(first?.textContent).toContain('build-box');
  expect(first?.querySelector('button')?.getAttribute('aria-disabled')).toBe('false');
  expect(second?.classList.contains('off')).toBe(true);
  expect(second?.textContent).toContain('Keychain');
  expect(second?.querySelector('button')?.getAttribute('aria-disabled')).toBe('true');
});

it('TH207: Copy asks first, then the hub copies from the chosen node', async () => {
  const copySignIn = vi.fn(() => Promise.resolve({ ok: true as const, value: { program: 'claude_code' as const, deviceId: 'd-2', copiedAt: '2026-12-08T08:00:00Z' } }));
  show({ sources: () => Promise.resolve({ ok: true as const, value: [source('d-2', 'PERMITTED')] }), copySignIn });
  await vi.waitFor(() => expect(rows()).toHaveLength(1));
  rows()[0]?.querySelector('button')?.click();
  flushSync();
  const dialog = document.querySelector('[role="dialog"], [role="alertdialog"]') ?? expect.fail('no question');
  expect(dialog.textContent).toContain('build-box');
  expect(copySignIn).not.toHaveBeenCalled();
  const confirm = [...dialog.querySelectorAll('button')].find((each) => each.textContent.trim() === 'Copy') ?? expect.fail('no Copy');
  confirm.click();
  await vi.waitFor(() => expect(copySignIn).toHaveBeenCalledWith('claude_code', 'd-2'));
});

it('ITG-012: a copy that the hub has can be copied again or removed, and Remove asks first', async () => {
  const removeSignIn = vi.fn(() => Promise.resolve({ ok: true as const, value: true }));
  const sources = vi.fn(() => Promise.resolve({ ok: true as const, value: [source('d-2', 'PERMITTED')] }));
  const copy = { program: 'claude_code' as const, deviceId: 'd-2', copiedAt: '2026-12-08T08:00:00Z' };
  show({ sources, removeSignIn, signIns: () => Promise.resolve({ ok: true as const, value: [copy] }) });
  await vi.waitFor(() => expect(document.body.textContent).toContain('Copied from build-box'));
  expect(sources).not.toHaveBeenCalled();
  const press = (label: string, within: ParentNode = document) => {
    const found = [...within.querySelectorAll('button')].find((each) => each.textContent.trim() === label) ?? expect.fail(`no ${label}`);
    found.click();
    flushSync();
  };
  press('Copy again');
  await vi.waitFor(() => expect(rows()).toHaveLength(1));
  press('Remove the copy');
  expect(removeSignIn).not.toHaveBeenCalled();
  press('Remove the copy', document.querySelector('[role="dialog"], [role="alertdialog"]') ?? expect.fail('no question'));
  await vi.waitFor(() => expect(removeSignIn).toHaveBeenCalledWith('claude_code'));
});

it('ITG-012: the page of a bot says if the hub has the sign-in and links to its place in Settings', async () => {
  showScreen(HubPlace, { bots: botsWith({}), program: 'claude_code' as const });
  await vi.waitFor(() => expect(document.body.textContent).toContain('no copy of the Claude Code sign-in'));
  expect(document.body.textContent).toContain('The runner of the hub is ready');
  expect(document.querySelector('a')?.getAttribute('href')).toBe('/settings?integration=agent-claude_code#settings-integrations');
});

it('ITG-012: the page of a bot reads the sign-in again when the person comes back from Settings', async () => {
  const copy = { program: 'claude_code' as const, deviceId: 'd-2', copiedAt: '2026-12-08T08:00:00Z' };
  const signIns = vi.fn<BotsApi['signIns']>(() => Promise.resolve({ ok: true, value: [copy] })).mockResolvedValueOnce({ ok: true, value: [] });
  showScreen(HubPlace, { bots: botsWith({ signIns }), program: 'claude_code' as const });
  await vi.waitFor(() => expect(document.body.textContent).toContain('no copy of the Claude Code sign-in'));
  flushSync(() => { workspace.active = false; });
  expect(signIns).toHaveBeenCalledOnce();
  flushSync(() => { workspace.active = true; });
  await vi.waitFor(() => expect(document.body.textContent).toContain('The hub has a copy of the Claude Code sign-in'));
});
