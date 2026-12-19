// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import MachineUpdateBanner from '../banner/MachineUpdateBanner.svelte';
import { fakeHub, FIXTURE_MACHINES, machine, read, rollout, settled } from './machines.fixture';

const mocks = vi.hoisted(() => ({ hub: undefined as unknown, goto: vi.fn() }));

vi.mock('$lib/hub/context', () => ({ useHub: () => mocks.hub }));
vi.mock('$app/navigation', () => ({ goto: mocks.goto }));
vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

let app: ReturnType<typeof mount> | undefined;

beforeEach(() => {
  installAnimations();
  mocks.goto.mockClear();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

async function show(updates: Parameters<typeof read>[0] = {}, machines = FIXTURE_MACHINES): Promise<HTMLElement> {
  mocks.hub = fakeHub({ MachineUpdates: read(updates, machines) }).hub;
  const target = document.createElement('div');
  document.body.append(target);
  app = mount(MachineUpdateBanner, { target });
  flushSync();
  await settled();
  return target;
}

it('UPD-004: the banner is a status that says the version and the number of machines, with "Review update"', async () => {
  const target = await show();
  const live = target.querySelector('[role="status"]');
  expect(live?.textContent).toContain('Anima 0.2.5 is available for 4 machines');
  const review = [...target.querySelectorAll('button')].find((each) => each.textContent.trim() === 'Review update');
  review?.click();
  expect(mocks.goto).toHaveBeenCalledWith(expect.stringMatching(/\/settings#settings-machine-updates$/u));
});

it('UPD-004: the status region stays in the page with no text when there is nothing to say', async () => {
  const target = await show({}, [machine('d', 'delta', 'UP_TO_DATE')]);
  expect(target.querySelector('[role="status"]')?.textContent.trim()).toBe('');
  const busy = await show({ rollout: rollout() });
  expect(busy.querySelector('[role="status"]')?.textContent.trim()).toBe('');
});

it('UPD-004: a person can close the banner', async () => {
  const target = await show();
  target.querySelector<HTMLButtonElement>('button[aria-label="Close"]')?.click();
  await settled();
  expect(target.querySelector('[role="status"]')?.textContent.trim()).toBe('');
});
