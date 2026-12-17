// @vitest-environment jsdom
import { mount, unmount } from 'svelte';
import { expect, it } from 'vitest';
import CopyDetail from '../status/CopyDetail.svelte';
import { copy } from './copies.fixture';

it('RNG-004 separates the local estimate and measured split in the active copy', async () => {
  const target = document.createElement('div');
  const model = copy({
    id: 'one',
    speed: { low: 1.3, high: 3.1, basis: 'GPU + CPU' },
    pool: { worker: 'Studio', remoteBytes: 2 ** 32, peerLayers: 2, localLayers: 12, measuredTps: 5.82 },
  });
  const app = mount(CopyDetail, { target, props: { copy: model, id: 'example' } });
  expect(target.textContent).toContain('Est. 1.3–3.1 tok/s');
  expect(target.textContent).toContain('Experimental pool');
  expect(target.textContent).toContain('12 here · 2 on Studio');
  expect(target.textContent).toContain('5.82 tok/s · synthetic trial');
  await unmount(app);
});
