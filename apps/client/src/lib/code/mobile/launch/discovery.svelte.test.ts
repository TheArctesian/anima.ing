// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { useHub } from '$lib/hub/context';
import { button } from '../remote/write.fixture';
import RemoteModel from './RemoteModel.svelte';

vi.mock('$lib/hub/context', () => ({ useHub: vi.fn() }));

it('queries only when expanded and keeps manual entry available if the next computer is unreachable', async () => {
  const answers: Record<string, unknown> = {
    MobileRemoteModels: { agentThreadLocalModels: ['@lmstudio/studio-model'] },
  };
  const mock = fakeHub(answers);
  vi.mocked(useHub).mockReturnValue(mock.hub);
  const choose = vi.fn();
  const props = $state({ device: 'studio', model: '@lmstudio/', disabled: false, supervised: true, choose });
  const app = mount(RemoteModel, { target: document.body, props });
  try {
    flushSync();
    expect(mock.requests).toHaveLength(0);
    flushSync(() => document.querySelector('summary')?.click());
    await vi.waitFor(() => button('studio-model'));

    answers['MobileRemoteModels'] = { code: 'unreachable', message: 'Offline' };
    flushSync(() => { props.device = 'laptop'; });
    expect(document.body.textContent).not.toContain('studio-model');
    await vi.waitFor(() => expect(document.body.textContent).toContain('Shared list unavailable.'));
    expect(mock.requests).toEqual([
      { operation: 'MobileRemoteModels', variables: { device: 'studio' } },
      { operation: 'MobileRemoteModels', variables: { device: 'laptop' } },
    ]);
    const input = document.querySelector('input') ?? expect.fail('Missing manual model input');
    expect(input.disabled).toBe(false);
    input.value = ' manual-id ';
    input.dispatchEvent(new Event('input', { bubbles: true }));
    expect(choose).toHaveBeenCalledWith('@lmstudio/manual-id');
  } finally {
    await unmount(app);
  }
});
