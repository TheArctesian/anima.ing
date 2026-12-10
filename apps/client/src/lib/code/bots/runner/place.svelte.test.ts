// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { BotsApi, HubRunner, SignInSource } from '../api';
import { NOW } from '../bots.fixture';
import { BotsState } from '../bots.svelte';
import HubPlace from './HubPlace.svelte';

vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

let app: ReturnType<typeof mount> | undefined;

beforeEach(() => {
  installAnimations();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.innerHTML = '';
});

const RUNNER: HubRunner = { state: 'READY', version: '0.9.0', slots: 2, activeRuns: 0, memoryMib: 8192, processors: 4, seenAt: null, egress: 'RESTRICTED', programs: [] };

function source(deviceId: string, copy: SignInSource['copy']): SignInSource {
  return { deviceId, program: 'claude_code', state: 'SIGNED_IN', copy, reportedAt: '2026-12-08T07:00:00Z' };
}

function show(api: Partial<BotsApi>): void {
  const bots = new BotsState({
    bots: () => Promise.resolve({ ok: true, value: { bots: [], nodes: new Map() } }),
    runner: () => Promise.resolve({ ok: true, value: RUNNER }),
    signIns: () => Promise.resolve({ ok: true, value: [] }),
    ...api,
  } as BotsApi, () => NOW, 'UTC');
  bots.nodes = new Map([['d-1', 'studio-mac'], ['d-2', 'build-box']]);
  const target = document.createElement('div');
  document.body.append(target);
  app = mount(HubPlace, { target, props: { bots, program: 'claude_code' } });
  flushSync();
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
