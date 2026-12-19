// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import { PLAN_FAILED_LINE } from '../start/plan';
import { failure, fakeHub, ok, plan, planned, read, rollout, settled } from './machines.fixture';
import { button, dialog, mountSection, text, unmountSection } from './section.fixture';

// The confirmation of "Update machines" (ROL-022, ROL-025) and the steps that the hub plans for it (OD-W72 of
// daemon-and-hub-update-plan.md).

const mocks = vi.hoisted(() => ({ hub: undefined as unknown }));

vi.mock('$lib/hub/context', () => ({ useHub: () => mocks.hub }));
vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

let hub: ReturnType<typeof fakeHub>;

beforeEach(() => {
  installAnimations();
});

afterEach(unmountSection);

async function open(answers: Parameters<typeof fakeHub>[0]): Promise<HTMLElement> {
  hub = fakeHub(answers);
  mocks.hub = hub.hub;
  return mountSection();
}

const sent = (operation: string) => hub.sent.filter((request) => request.operation === operation);

/** The plan of the hub for the fixture: its choice first, the machine not connected and the hub's own computer last. */
const HUB_PLAN = plan([
  [planned('a', 'alpha')],
  [planned('b', 'bravo')],
  [planned('c', 'charlie', { connected: false })],
  [planned('h', 'hub-box', { hubComputer: true })],
]);

it('OD-W72, ROL-025, ROL-039: the confirmation names the first machine, then the remaining steps that the hub plans, with the hub computer last', async () => {
  const target = await open({ MachineUpdates: read(), RolloutPlan: HUB_PLAN, StartRollout: ok({ startRollout: rollout() }) });
  button('Update machines', target).click();
  await settled();
  const words = text(dialog());
  expect(words).toContain('Update machines to 0.2.5');
  expect(words).toContain('4 machines take Anima 0.2.5.');
  expect(words).toContain('alpha updates first.');
  const steps = [...dialog().querySelectorAll('ul[aria-label="Remaining steps"] li')].map((each) => text(each).trim());
  expect(steps).toEqual(['Step 2 bravo', 'Step 3 charlie', "Step 4 hub-box, the hub's own computer"]);
  expect(words).toContain('1 machine is not connected. It updates when it connects.');
  expect(words).not.toContain('steps of at most a quarter of the machines');
  expect(words).not.toMatch(/restart the hub/iu);
  expect(sent('RolloutPlan')).toEqual([{ operation: 'RolloutPlan', variables: { version: '0.2.5', firstDeviceId: null } }]);
  const options = [...dialog().querySelectorAll('option')].map((each) => each.textContent);
  expect(options).toEqual(['Chosen by the hub', 'alpha', 'bravo']);
  button('Update machines', dialog()).click();
  await settled();
  expect(sent('StartRollout')).toEqual([{ operation: 'StartRollout', variables: { version: '0.2.5', firstDeviceId: null } }]);
});

it('OD-W72: a changed first machine reads the plan again, and an answer to the choice before it is dropped', async () => {
  let late: ((value: ReturnType<typeof plan>) => void) | undefined;
  const target = await open({
    MachineUpdates: read(),
    RolloutPlan: (variables) => {
      if (variables['firstDeviceId'] === 'b') return plan([[planned('b', 'bravo')], [planned('a', 'alpha')]]);
      return new Promise((resolve) => { late = resolve; });
    },
  });
  button('Update machines', target).click();
  await settled();
  expect(text(dialog())).toContain('Reading the planned steps from the hub.');
  const select = dialog().querySelector('select');
  if (select === null) throw new Error('no select');
  select.value = 'b';
  select.dispatchEvent(new Event('change', { bubbles: true }));
  await settled();
  expect(sent('RolloutPlan').map((each) => each.variables)).toEqual([
    { version: '0.2.5', firstDeviceId: null },
    { version: '0.2.5', firstDeviceId: 'b' },
  ]);
  late?.(HUB_PLAN);
  await settled();
  expect(text(dialog())).toContain('bravo updates first.');
  expect(text(dialog())).not.toContain('alpha updates first.');
});

it('OD-W72: a failed read of the plan shows the line of before and an error line, and the start still goes', async () => {
  const target = await open({ MachineUpdates: read(), RolloutPlan: failure('unreachable', 'secret hub text'), StartRollout: ok({ startRollout: rollout() }) });
  button('Update machines', target).click();
  await settled();
  const words = text(dialog());
  expect(words).toContain('steps of at most a quarter of the machines, 10 minutes apart');
  expect(words).toContain(PLAN_FAILED_LINE);
  expect(words).toContain('1 machine is not connected. It updates when it connects.');
  expect(words).not.toContain('secret hub text');
  button('Update machines', dialog()).click();
  await settled();
  expect(sent('StartRollout')).toHaveLength(1);
});

it('OD-W72: a plan that the hub would refuse says why, and the press still asks the hub', async () => {
  const target = await open({ MachineUpdates: read(), RolloutPlan: plan([], 'NO_MACHINE'), StartRollout: failure('CONFLICT', 'No machine can take this release now.') });
  button('Update machines', target).click();
  await settled();
  expect(text(dialog())).toContain('No machine can take this release now.');
  expect(dialog().querySelector('ul[aria-label="Remaining steps"]')).toBeNull();
  button('Update machines', dialog()).click();
  await settled();
  expect(sent('StartRollout')).toHaveLength(1);
});

it('ROL-025: a person can choose the first machine before the press', async () => {
  const target = await open({ MachineUpdates: read(), StartRollout: ok({ startRollout: rollout() }) });
  button('Update machines', target).click();
  await settled();
  const select = dialog().querySelector('select');
  if (select === null) throw new Error('no select');
  select.value = 'b';
  select.dispatchEvent(new Event('change', { bubbles: true }));
  flushSync();
  button('Update machines', dialog()).click();
  await settled();
  expect(sent('StartRollout')[0]?.variables).toEqual({ version: '0.2.5', firstDeviceId: 'b' });
});

it('ROL-022: a refused start shows the hub sentence in the sheet and keeps it open', async () => {
  const target = await open({ MachineUpdates: read(), StartRollout: failure('CONFLICT', 'A rollout is open.') });
  button('Update machines', target).click();
  await settled();
  button('Update machines', dialog()).click();
  await settled();
  expect(dialog().querySelector('[role="alert"]')?.textContent).toBe('A rollout is open.');
});
