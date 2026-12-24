import { expect, it } from 'vitest';
import type { ImageUpdate } from '$lib/containers/api';
import { updateMark } from '$lib/containers/rows';
import { createRequestHub, NO_HUB_ADDRESS } from '$lib/hub/hub';
import { CONTAINERS, MACHINES } from '../hosting.fixture';
import { placeGroups, update as words, type Place } from '../list';
import { skipsApi } from './api';
import { ignored, restored } from './skips';

const NEWER = `sha256:${'c'.repeat(64)}`;
const update = (change: Partial<ImageUpdate>): ImageUpdate => ({
  containerId: 'c'.repeat(64), container: 'watchtower', image: 'containrrr/watchtower', state: 'NEWER_IMAGE', reason: null,
  localDigest: `sha256:${'a'.repeat(64)}`, registryDigest: NEWER, ...change,
});

it('HOST-056: an ignored newer image is in no count of newer images, and says so', () => {
  expect(updateMark(update({ state: 'SKIPPED' }))).toEqual({
    newer: false, state: 'SKIPPED', words: 'Update ignored', image: 'containrrr/watchtower', digest: NEWER,
  });
  expect(updateMark(update({})).newer).toBe(true);
});

it('HOST-056: a project whose only newer image is ignored says Update ignored, and Newer image again after Undo', () => {
  const answers = ['a', 'b'].map((digit) => update({ containerId: digit.repeat(64), container: digit, image: 'example/tracks:0.36' }));
  const project = (updates: readonly ImageUpdate[]) => {
    const places: readonly Place[] = MACHINES.map((machine) => ({ ...machine, status: 'ready', problem: '', containers: CONTAINERS[machine.id] ?? [], updates }));
    const row = placeGroups(places, { search: '', machine: 'm-pop', show: 'all', view: 'applications' })[0]?.rows[0];
    return row === undefined ? '' : `${row.name}: ${words(row)}`;
  };
  const skipped = ignored(answers, 'example/tracks:0.36', NEWER);
  expect(project(skipped)).toBe('immich: Update ignored');
  expect(project(restored(skipped, 'example/tracks:0.36'))).toBe('immich: Newer image');
  expect(project([skipped[0] ?? update({}), { ...update({}), containerId: 'b'.repeat(64), state: 'NOT_KNOWN', reason: 'REGISTRY_NOT_READ' }])).toBe('immich: Not known');
});

it('HOST-056: a skip marks only the newer image of that image and digest, and Undo lists it again', () => {
  const answers = [update({}), update({ container: 'other', registryDigest: `sha256:${'d'.repeat(64)}` }), update({ image: 'nginx:1' })];
  const after = ignored(answers, 'containrrr/watchtower', NEWER);
  expect(after.map((each) => each.state)).toEqual(['SKIPPED', 'NEWER_IMAGE', 'NEWER_IMAGE']);
  expect(restored(after, 'containrrr/watchtower').map((each) => each.state)).toEqual(['NEWER_IMAGE', 'NEWER_IMAGE', 'NEWER_IMAGE']);
});

it('HOST-056: the calls send the image and the digest as the hub names them', async () => {
  const sent: unknown[] = [];
  const answers = [{ data: { skipUpdate: { subject: 'docker.io/containrrr/watchtower:latest', skipped: NEWER } } }, { data: { unskipUpdate: true } }];
  const hub = createRequestHub({
    address: NO_HUB_ADDRESS,
    token: () => Promise.resolve('token'),
    fetch: (_, init) => {
      if (typeof init?.body !== 'string') throw new Error('Expected JSON');
      sent.push(JSON.parse(init.body));
      return Promise.resolve(new Response(JSON.stringify(answers[sent.length - 1]), { status: 200 }));
    },
  });
  const calls = skipsApi(hub);
  await expect(calls.skip('m-pop', 'containrrr/watchtower', NEWER)).resolves.toEqual({ ok: true, value: null });
  await expect(calls.unskip('m-pop', 'containrrr/watchtower')).resolves.toEqual({ ok: true, value: true });
  const target = { deviceId: 'm-pop', kind: 'IMAGE_DIGEST', subject: 'containrrr/watchtower' };
  expect(sent).toMatchObject([{ variables: { target, skipped: NEWER } }, { variables: { target } }]);
});
