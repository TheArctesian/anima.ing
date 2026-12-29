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
  expect(installs.of('owntracks-recorder')).toMatchObject({
    line: 'The Compose or environment file failed validation on the device.', running: false,
    apply: { id: QUEUED.id, state: 'failed' },
  });
});

it('H76: retry reads the bound operation again and never submits another install', async () => {
  const calls = fakeCalls();
  calls.applies = [{ ...QUEUED, deviceId: 'different' }];
  const installs = new Installs(calls, () => Promise.resolve());
  const recipe = entry('owntracks-recorder');
  await installs.start(recipe, 'm-nas');
  expect(installs.of(recipe.id)).toMatchObject({ canRetryRead: true, apply: QUEUED });
  await installs.start(recipe, 'm-nas');
  calls.applies = [{ ...QUEUED, state: 'done', health: 'unhealthy' }];
  const pending = installs.retryRead(recipe.id);
  expect(installs.of(recipe.id)).toMatchObject({ running: true, canRetryRead: true, apply: QUEUED });
  await Promise.all([pending, installs.retryRead(recipe.id)]);
  expect(installs.of(recipe.id)).toMatchObject({ running: false, apply: { id: QUEUED.id, state: 'done', health: 'unhealthy' } });
  expect(calls.installsAsked).toHaveLength(1);
});

it('H60 and H76: a refusal or missing status has its own message and only known jobs offer a read retry', async () => {
  const calls = fakeCalls();
  const installs = new Installs(
    { ...calls, install: () => Promise.resolve({ ok: true, value: { refusal: 'INSTALL_NOT_BUILT', reason: 'Needs task H6.', apply: null, shownOnce: [] } }) },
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
  expect(forgotten.of('owntracks-recorder')).toMatchObject({
    line: 'This install has no readable status.', running: false, canRetryRead: true, apply: QUEUED,
  });
});

it('H288: the named values stay until Hide or the next install, and the address is a web interface at a published port', async () => {
  const calls = fakeCalls();
  const file = 'services:\n  app:\n    image: example/app@sha256:0\n    ports:\n      - target: 80\n        published: 8080\n';
  const values = [{ variable: 'API_KEY', label: 'API key for apps that call it', value: 'secret-value' }];
  const asked: string[] = [];
  const installs = new Installs({
    ...calls,
    install: () => Promise.resolve({ ok: true, value: { refusal: null, reason: null, apply: QUEUED, shownOnce: values } }),
    addresses: (deviceId) => {
      asked.push(deviceId);
      return Promise.resolve({ ok: true, value: [{ id: 'a', label: 'app', url: 'http://nas:8080/' }, { id: 'b', label: 'db', url: 'http://nas:5432/' }] });
    },
  }, () => Promise.resolve());
  const recipe = { ...entry('owntracks-recorder'), composeFile: file };
  await installs.start(recipe, 'm-nas');
  expect(asked).toEqual(['m-nas']);
  expect(installs.shownOf(recipe.id)).toEqual({ values, addresses: [{ id: 'a', label: 'app', url: 'http://nas:8080/' }] });
  installs.hide(recipe.id);
  expect(installs.shownOf(recipe.id)).toBeNull();

  const failed = fakeCalls();
  failed.applies = [{ ...QUEUED, state: 'failed', reason: 'file_not_permitted' }];
  const answers = [values, []];
  const kept = new Installs({ ...failed, install: () => Promise.resolve({ ok: true, value: { refusal: null, reason: null, apply: QUEUED, shownOnce: answers.shift() ?? [] } }) }, () => Promise.resolve());
  await kept.start(recipe, 'm-nas');
  expect(kept.shownOf(recipe.id)).toEqual({ values, addresses: [] });
  await kept.start(recipe, 'm-nas');
  expect(kept.shownOf(recipe.id)).toBeNull();

  const none = new Installs(fakeCalls(), () => Promise.resolve());
  await none.start(entry('owntracks-recorder'), 'm-nas');
  expect(none.shownOf('owntracks-recorder')).toBeNull();
});

it('H288: an unsupported install explains the version problem without repeating the write', async () => {
  let requests = 0;
  const installs = new Installs({
    ...fakeCalls(),
    install: () => {
      requests++;
      return Promise.resolve({ ok: false, error: { code: 'unserved', message: 'Unsupported' } });
    },
  });
  await installs.start(entry('owntracks-recorder'), 'm-nas');
  expect(requests).toBe(1);
  expect(installs.of('owntracks-recorder')).toMatchObject({ incompatible: true, running: false });
});
