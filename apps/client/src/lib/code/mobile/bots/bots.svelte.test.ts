// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { BotsApi } from '../../bots/api';
import { aBot, aTrigger, NOW } from '../../bots/bots.fixture';
import { BotsState } from '../../bots/bots.svelte';
import BotsHost from './tests/BotsHost.svelte';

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

function show(): BotsState {
  const api = {
    bots: () => Promise.resolve({ ok: true, value: { bots: [aBot({ name: 'notes', id: 'bot-2' }), aBot({ activeRun: 'th-1', activeWorkers: 2 })], nodes: new Map([['dev-1', 'studio-mac']]) } }),
    pause: () => Promise.resolve({ ok: true, value: aBot({ state: 'PAUSED' }) }),
    resume: () => Promise.resolve({ ok: true, value: aBot() }),
    triggers: () => Promise.resolve({ ok: true, value: [aTrigger({ thread: 'th-1' })] }),
  } as unknown as BotsApi;
  const bots = new BotsState(api, () => NOW, 'UTC');
  const target = document.createElement('div');
  document.body.append(target);
  app = mount(BotsHost, { target, props: { bots } });
  flushSync();
  return bots;
}

it('THR-282: the phone lists the bots, the working one first, with its workers', async () => {
  show();
  await vi.waitFor(() => expect(document.querySelectorAll('[aria-label="Bots"] li')).toHaveLength(2));
  const rows = [...document.querySelectorAll('[aria-label="Bots"] li')].map((row) => row.textContent.replace(/\s+/g, ' ').trim());
  expect(rows[0]).toContain('triage');
  expect(rows[0]).toContain('2 workers');
  expect(rows[1]).toContain('Next run 09:00 on studio-mac');
});

it('THR-282: a row opens the Home of the bot as a sheet', async () => {
  const bots = show();
  await vi.waitFor(() => expect(document.querySelector('[aria-label="Bots"] button')).not.toBeNull());
  document.querySelector<HTMLButtonElement>('[aria-label="Bots"] button')?.click();
  flushSync();
  expect(bots.chosen).toBe('bot-1');
  await vi.waitFor(() => expect(document.querySelector('[role="dialog"]')?.textContent).toContain('In progress'));
});

it('pauses and resumes the selected bot from its Home sheet', async () => {
  const bots = show();
  await vi.waitFor(() => expect(bots.loaded).toBe(true));
  bots.open('bot-1');
  flushSync();
  const action = (name: string) => [...document.querySelectorAll('button')].find((item) => item.textContent.trim() === name);
  action('Pause')?.click();
  await vi.waitFor(() => expect(bots.bot?.state).toBe('PAUSED'));
  action('Resume')?.click();
  await vi.waitFor(() => expect(action('Pause')).toBeDefined());
});
