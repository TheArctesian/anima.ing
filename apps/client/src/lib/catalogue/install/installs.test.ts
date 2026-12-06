import { expect, it } from 'vitest';
import { ENTRIES, QUEUED, fakeCalls } from '$lib/containers/containers.fixture';
import { Installs } from './installs.svelte';

const entry = (id: string) => ENTRIES.find((each) => each.id === id) ?? ENTRIES[0];

it('H60, OD-HOST-50: a generated entry names the digest that its description showed', async () => {
  const calls = fakeCalls();
  await new Installs(calls, () => Promise.resolve()).start(entry('jellyfin'), 'm-pop');
  expect(calls.installsAsked).toEqual([['jellyfin', 'm-pop', 'sha256:0']]);
});

it('H60: the line follows each state of the apply and stops at the end', async () => {
  const calls = fakeCalls();
  calls.applies = [{ ...QUEUED, state: 'running' }, { ...QUEUED, state: 'failed', reason: 'file_not_permitted' }];
  const installs = new Installs(calls, () => Promise.resolve());
  await installs.start(entry('owntracks-recorder'), 'm-nas');
  expect(installs.of('owntracks-recorder')).toEqual({ line: 'The Compose or environment file failed validation on the device.', running: false });
});

it('H60: a refusal, an error of the hub and an apply that the hub lost each end the install with their line', async () => {
  const calls = fakeCalls();
  const installs = new Installs(
    { ...calls, install: () => Promise.resolve({ ok: true, value: { refusal: 'INSTALL_NOT_BUILT', reason: 'Needs task H6.', apply: null } }) },
    () => Promise.resolve(),
  );
  await installs.start(entry('postgresql'), 'm-nas');
  expect(installs.of('postgresql')).toEqual({ line: 'Needs task H6.', running: false });

  calls.fail = { code: 'FORBIDDEN', message: 'An operator session is required.' };
  const refused = new Installs(calls, () => Promise.resolve());
  await refused.start(entry('owntracks-recorder'), 'm-nas');
  expect(refused.of('owntracks-recorder')?.line).toBe('An operator session is required.');

  const lost = fakeCalls();
  lost.applies = [];
  const forgotten = new Installs(lost, () => Promise.resolve());
  await forgotten.start(entry('owntracks-recorder'), 'm-nas');
  expect(forgotten.of('owntracks-recorder')).toEqual({ line: 'The hub no longer has this install.', running: false });
});
