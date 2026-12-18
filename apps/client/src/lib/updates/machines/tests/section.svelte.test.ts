// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { installAnimations } from '$lib/forms/animations.fixture';
import MachineUpdatesSection from '../MachineUpdatesSection.svelte';
import { failure, fakeHub, FIXTURE_MACHINES, machine, NOW, ok, read, rollout, settled } from './machines.fixture';

const mocks = vi.hoisted(() => ({ hub: undefined as unknown }));

vi.mock('$lib/hub/context', () => ({ useHub: () => mocks.hub }));
vi.mock('motion', async (importOriginal) => ({
  ...(await importOriginal<typeof import('motion')>()),
  animate: (await import('$lib/motion/engine.fixture')).fakeRun,
}));

let app: ReturnType<typeof mount> | undefined;
let hub: ReturnType<typeof fakeHub>;

beforeEach(() => {
  installAnimations();
});

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  document.body.replaceChildren();
});

async function open(answers: Parameters<typeof fakeHub>[0], localHub = false): Promise<HTMLElement> {
  hub = fakeHub(answers);
  mocks.hub = hub.hub;
  const target = document.createElement('div');
  document.body.append(target);
  app = mount(MachineUpdatesSection, { target, props: { localHub, now: () => NOW } });
  flushSync();
  await settled();
  return target;
}

const button = (label: string, root: ParentNode = document.body): HTMLButtonElement => {
  const found = [...root.querySelectorAll('button')].find((each) => each.textContent.trim() === label);
  if (found === undefined) throw new Error(`no button ${label}`);
  return found;
};
const sent = (operation: string) => hub.sent.filter((request) => request.operation === operation);
const text = (root: ParentNode = document.body) => root.textContent.replace(/\s+/g, ' ');
const dialog = (): HTMLElement => {
  const found = document.querySelector<HTMLElement>('[role="dialog"]');
  if (found === null) throw new Error('no dialog');
  return found;
};

it('ROL-051, ROL-006: the section gives the hub version, the releases, the versions in use and the fault of the release host in words', async () => {
  const target = await open({
    MachineUpdates: read({ releaseHost: { at: 'x', fault: 'UNREACHABLE', missing: [{ version: '0.8.38', target: 'linux-x86_64' }] } }),
  });
  const words = text(target);
  expect(words).toContain('Anima 0.2.5');
  expect(words).toContain('0.2.5 for linux-x86_64');
  expect(words).toContain('5 machines have 0.2.4. 2 machines have 0.2.3.');
  expect(words).toContain('The release host did not answer.');
  expect(words).toContain('0.8.38 for linux-x86_64 is not on the release host.');
});

it('ROL-020: a hub on this computer says that it updates with the application, with no button; another shows only its version', async () => {
  const local = await open({ MachineUpdates: read() }, true);
  expect(text(local)).toContain('The hub updates with the application on this computer.');
  const row = [...local.querySelectorAll('.row')].find((each) => each.textContent.includes('The hub updates with'));
  expect(row?.querySelector('button')).toBeNull();
  await unmount(app as ReturnType<typeof mount>);
  app = undefined;
  document.body.replaceChildren();
  const remote = await open({ MachineUpdates: read() }, false);
  expect(text(remote)).not.toContain('updates with the application');
});

it('ROL-022: "Update machines" shows when a machine can take a release and no rollout is open', async () => {
  const target = await open({ MachineUpdates: read() });
  expect(button('Update machines', target)).toBeDefined();
  await unmount(app as ReturnType<typeof mount>);
  app = undefined;
  document.body.replaceChildren();
  const busy = await open({ MachineUpdates: read({ rollout: rollout() }) });
  expect([...busy.querySelectorAll('button')].some((each) => each.textContent.trim() === 'Update machines')).toBe(false);
});

it('ROL-025, ROL-039: the confirmation gives the version, the count, the first machine, the machines not connected and the steps, and no step of the hub', async () => {
  const target = await open({ MachineUpdates: read(), StartRollout: ok({ startRollout: rollout() }) });
  button('Update machines', target).click();
  await settled();
  const words = text(dialog());
  expect(words).toContain('Update machines to 0.2.5');
  expect(words).toContain('4 machines take Anima 0.2.5.');
  expect(words).toContain('1 machine is not connected. It updates when it connects.');
  expect(words).toContain('steps of at most a quarter of the machines, 10 minutes apart');
  expect(words).not.toMatch(/restart the hub/iu);
  const options = [...dialog().querySelectorAll('option')].map((each) => each.textContent);
  expect(options).toEqual(['Chosen by the hub', 'alpha', 'bravo']);
  button('Update machines', dialog()).click();
  await settled();
  expect(sent('StartRollout')).toEqual([{ operation: 'StartRollout', variables: { version: '0.2.5', firstDeviceId: null } }]);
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

it('ROL-023, ROL-026: a rollout in progress shows its version, who started it, its steps with machine states and the time to the next step', async () => {
  const machines = [machine('a', 'alpha', 'UP_TO_DATE'), machine('b', 'bravo', 'WAITING_FOR_STEP'), machine('c', 'charlie', 'WAITING_FOR_STEP')];
  const target = await open({ MachineUpdates: read({ rollout: rollout() }, machines) });
  const panel = target.querySelector('.rollout') as HTMLElement;
  const words = text(panel);
  expect(words).toContain('Anima 0.2.5');
  expect(words).toContain('Running');
  expect(words).toContain('Started by a person');
  expect(words).toContain('Step 1 Passed its check');
  expect(words).toContain('alpha Up to date');
  expect(words).toContain('Step 2 Not started');
  expect(words).toContain('bravo Waiting for its step');
  expect(words).toContain('The next step starts now.');
});

it('ROL-022: Pause sends the pause, and Stop and Roll back each ask first', async () => {
  const target = await open({
    MachineUpdates: read({ rollout: rollout() }),
    PauseRollout: ok({ pauseRollout: rollout({ state: 'PAUSED' }) }),
    StopRollout: ok({ stopRollout: rollout({ state: 'STOPPED' }) }),
    RollBackRollout: ok({ rollBackRollout: rollout({ state: 'ROLLED_BACK' }) }),
  });
  button('Pause', target).click();
  await settled();
  expect(sent('PauseRollout')[0]?.variables).toEqual({ id: 'r1', paused: true });
  button('Stop', target).click();
  await settled();
  expect(sent('StopRollout')).toHaveLength(0);
  button('Stop', dialog()).click();
  await settled();
  expect(sent('StopRollout')[0]?.variables).toEqual({ id: 'r1' });
  button('Roll back', target).click();
  await settled();
  expect(sent('RollBackRollout')).toHaveLength(0);
  expect(dialog().textContent).toContain('goes back to its previous version');
});

it('ROL-027: a rollout that stopped for a machine names it and its cause, and offers Continue and Roll back', async () => {
  const machines = [machine('b', 'bravo', 'ROLLED_BACK', {}, { cause: 'START_FAILED' })];
  const target = await open({
    MachineUpdates: read({ rollout: rollout({ state: 'STOPPED', stoppedFor: 'b' }) }, machines),
    PauseRollout: ok({ pauseRollout: rollout() }),
  });
  expect(text(target.querySelector('.rollout') as HTMLElement)).toContain('The rollout stopped for bravo. Rolled back: the new version did not start.');
  button('Roll back', target);
  button('Continue', target).click();
  await settled();
  expect(sent('PauseRollout')[0]?.variables).toEqual({ id: 'r1', paused: false });
});

it('ROL-039: after the end, the last rollout stays with one summary line', async () => {
  const answers: Parameters<typeof fakeHub>[0] = { MachineUpdates: read({ rollout: rollout() }) };
  const target = await open(answers);
  answers.MachineUpdates = read({ rollout: null }, [machine('c', 'charlie', 'NOT_CONNECTED'), machine('d', 'delta', 'NOT_CONNECTED')]);
  window.dispatchEvent(new Event('anima-hub-settings-applied'));
  await settled();
  expect(text(target.querySelector('.rollout') as HTMLElement)).toContain('Done. 2 machines wait.');
  expect([...target.querySelectorAll('.rollout button')]).toHaveLength(0);
});

it('ROL-028, ROL-032: a row has Hold, or Release hold, and Try again for a rolled-back machine, each sent to the hub', async () => {
  const machines = [machine('r', 'rolled', 'ROLLED_BACK', {}, { cause: 'NO_CHECK' }), machine('h', 'held', 'HELD', {}, { held: true })];
  const target = await open({
    MachineUpdates: read({}, machines),
    HoldDeviceUpdate: ok({ holdDeviceUpdate: machines[0]?.update }),
    TryDeviceUpdateAgain: ok({ tryDeviceUpdateAgain: machines[0]?.update }),
  });
  expect(text(target)).toContain('Rolled back: the new version passed no check in 3 minutes');
  button('Try again', target).click();
  await settled();
  expect(sent('TryDeviceUpdateAgain')[0]?.variables).toEqual({ deviceId: 'r' });
  button('Release hold', target).click();
  await settled();
  expect(sent('HoldDeviceUpdate')[0]?.variables).toEqual({ deviceId: 'h', held: false });
  button('Hold', target).click();
  await settled();
  expect(sent('HoldDeviceUpdate')[1]?.variables).toEqual({ deviceId: 'r', held: true });
});

it('ROL-022: the section has no "Update now" or "Roll back" for one machine, which the hub cannot do', async () => {
  const target = await open({ MachineUpdates: read({}, FIXTURE_MACHINES) });
  const rows = target.querySelectorAll('ul[aria-label="Machines"] button');
  expect([...rows].map((each) => each.textContent.trim())).not.toContain('Update now');
  expect([...rows].map((each) => each.textContent.trim())).not.toContain('Roll back');
});

it('ROL-046, SET-005: the three values save at once and show "Saved"', async () => {
  const target = await open({ MachineUpdates: read(), SetUpdateSetting: ok({ setUpdateSetting: { automatically: 'MACHINES', window: null } }) });
  const options = [...target.querySelectorAll('[role="radiogroup"][aria-label="Update automatically"] [role="radio"]')];
  expect(options.map((each) => each.textContent.trim())).toEqual(['Off', 'Machines', 'Machines and hub']);
  expect(options[2]?.getAttribute('aria-checked')).toBe('true');
  (options[1] as HTMLElement).click();
  await settled();
  expect(sent('SetUpdateSetting')[0]?.variables).toEqual({ automatically: 'MACHINES', window: null });
  expect(text(target)).toContain('Saved');
});

it('ROL-046: a refused choice goes back to what the hub holds and says "Not saved"', async () => {
  const target = await open({ MachineUpdates: read(), SetUpdateSetting: failure('INTERNAL') });
  const options = [...target.querySelectorAll('[role="radiogroup"][aria-label="Update automatically"] [role="radio"]')];
  (options[0] as HTMLElement).click();
  await settled();
  expect(text(target)).toContain('Not saved');
  expect(options[2]?.getAttribute('aria-checked')).toBe('true');
});

it('ROL-048, SET-005: the window saves with one "Save changes", enabled only when something changed', async () => {
  const saved = { automatically: 'MACHINES' as const, window: { days: ['MON' as const], start: '02:00', hours: 4, timeZone: 'UTC' } };
  const target = await open({ MachineUpdates: read({ setting: saved }), SetUpdateSetting: ok({ setUpdateSetting: saved }) });
  const save = button('Save changes', target);
  expect(save.getAttribute('aria-disabled')).toBe('true');
  const hours = target.querySelector<HTMLInputElement>('input[type="number"]');
  if (hours === null) throw new Error('no hours');
  hours.value = '6';
  hours.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  expect(save.getAttribute('aria-disabled')).toBe('false');
  save.click();
  await settled();
  expect(sent('SetUpdateSetting')[0]?.variables).toEqual({ automatically: 'MACHINES', window: { days: ['MON'], start: '02:00', hours: 6, timeZone: 'UTC' } });
});

it('ROL-048: a window the hub would refuse is not sent, and its sentence shows', async () => {
  const saved = { automatically: 'MACHINES' as const, window: { days: ['MON' as const], start: '02:00', hours: 4, timeZone: 'UTC' } };
  const target = await open({ MachineUpdates: read({ setting: saved }) });
  const hours = target.querySelector<HTMLInputElement>('input[type="number"]');
  if (hours === null) throw new Error('no hours');
  hours.value = '30';
  hours.dispatchEvent(new Event('input', { bubbles: true }));
  flushSync();
  button('Save changes', target).click();
  await settled();
  expect(sent('SetUpdateSetting')).toHaveLength(0);
  expect(target.querySelector('form [role="alert"]')?.textContent).toBe('Enter 1 to 24 hours.');
});

it('SET-005: a failed load shows a fixed sentence and Retry reads again', async () => {
  const answers: Parameters<typeof fakeHub>[0] = { MachineUpdates: failure('unreachable', 'secret hub text') };
  const target = await open(answers);
  expect(target.querySelector('[role="alert"]')?.textContent).toBe('Could not load the updates of the machines.');
  expect(text(target)).not.toContain('secret hub text');
  answers.MachineUpdates = read();
  button('Retry', target).click();
  await settled();
  expect(text(target)).toContain('Anima 0.2.5');
});
