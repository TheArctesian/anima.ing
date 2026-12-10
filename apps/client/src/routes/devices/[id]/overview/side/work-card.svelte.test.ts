// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import type { MachineWork, MachineWorkCalls } from '$lib/devices/work/api';
import type { HubResult } from '$lib/hub/hub';
import WorkCard from './WorkCard.svelte';
import { TAKES_WORK } from './work';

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
  document.body.replaceChildren();
});

/** A hub that keeps one machine's work state and changes it as `setDeviceWork` does. */
function fakeCalls(start: MachineWork | null) {
  let work = start;
  const sent: string[] = [];
  const calls: MachineWorkCalls = {
    read: () => Promise.resolve<HubResult<MachineWork | null>>({ ok: true, value: work }),
    setOn: (_id, next) => {
      sent.push(`on ${String(next)}`);
      work = { ...(work ?? { onAtMachine: false, heldOffUntil: null, excluded: false }), onInHub: next };
      return Promise.resolve({ ok: true, value: true });
    },
    setExcluded: (_id, next) => {
      sent.push(`excluded ${String(next)}`);
      if (work === null) return Promise.resolve({ ok: true, value: false });
      work = { ...work, excluded: next };
      return Promise.resolve({ ok: true, value: true });
    },
  };
  return { calls, sent };
}

async function settled(): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
}

async function open(calls: MachineWorkCalls): Promise<void> {
  app = mount(WorkCard, { target: document.body, props: { calls, deviceId: 'd1', now: () => new Date('2026-12-05T12:00:00Z') } });
  flushSync();
  await settled();
}

const switchNamed = (id: string) => document.querySelector<HTMLElement>(`[role="switch"][aria-labelledby="${id}"]`);

it('USE-008: says that the daemon takes work, and shows the hub switch of a machine that is off at the machine', async () => {
  const { calls } = fakeCalls({ onAtMachine: false, onInHub: true, heldOffUntil: null, excluded: false });
  await open(calls);
  expect(document.body.textContent).toContain(TAKES_WORK);
  expect(document.querySelector('#overview-work-line')?.textContent).toContain('Off at the machine');
  expect(document.querySelector('#overview-work-line code')?.textContent).toBe('anima-daemon work on');
  expect(switchNamed('overview-work-on')?.getAttribute('aria-checked')).toBe('true');
});

it('USE-004: turning the switch off sends it to the hub and reads the state again', async () => {
  const { calls, sent } = fakeCalls({ onAtMachine: true, onInHub: true, heldOffUntil: null, excluded: false });
  await open(calls);
  switchNamed('overview-work-on')?.click();
  await settled();
  expect(sent).toEqual(['on false']);
  expect(switchNamed('overview-work-on')?.getAttribute('aria-checked')).toBe('false');
  expect(document.querySelector('#overview-work-line')?.textContent).toContain('Off in the hub');
});

it('ROU-006: the exclusion waits until the hub holds a work state of the machine', async () => {
  const { calls, sent } = fakeCalls(null);
  await open(calls);
  const named = switchNamed('overview-work-named');
  expect(named?.getAttribute('aria-disabled')).toBe('true');
  named?.click();
  await settled();
  expect(sent).toEqual([]);
  expect(document.querySelector('#overview-work-line')?.textContent).toContain('has not asked the hub');
});
