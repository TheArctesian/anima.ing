// @vitest-environment jsdom
import { mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import type { Hub } from '$lib/hub/hub';
import MobileCode from './MobileCode.svelte';

let hub: Hub;
let app: ReturnType<typeof mount> | undefined;
vi.mock('$app/state', () => ({ page: { url: new URL('https://hub.test/code?thread=thread-a') } }));
vi.mock('$lib/hub/context', () => ({ useHub: () => hub }));

afterEach(async () => {
  if (app !== undefined) await unmount(app);
  app = undefined;
  localStorage.clear();
  vi.restoreAllMocks();
});

it('keeps the draft visible but cannot send while the computer withdraws its prompt offer', async () => {
  const offer = { process: 'process-a', revision: 1, actions: ['prompt'], requests: [], stopTargets: [] };
  const answers: Record<string, unknown> = {
    MobileRemoteOperator: { me: { id: 'operator-a' } },
    MobileThreadSnapshot: { agentThread: {
      summary: { id: 'thread-a', deviceId: 'device-a', program: 'codex', state: 'idle', title: 'Checkout', repository: null },
      entries: [], lastSequence: '0',
    } },
    MobileRemoteControl: { agentThreadControl: { thread: 'thread-a', offer } },
  };
  const fake = fakeHub(answers);
  hub = fake.hub;
  vi.spyOn(document, 'visibilityState', 'get').mockReturnValue('visible');
  app = mount(MobileCode, { target: document.body });
  await vi.waitFor(() => expect(document.querySelector('textarea')).not.toBeNull());
  const field = document.querySelector('textarea');
  if (field === null) throw new Error('Missing composer');
  field.value = 'Keep this draft while the computer reconnects';
  field.dispatchEvent(new Event('input', { bubbles: true }));
  await vi.waitFor(() => expect(document.querySelector<HTMLButtonElement>('[aria-label="Send follow-up"]')?.disabled).toBe(false));
  answers['MobileRemoteControl'] = { agentThreadControl: { thread: 'thread-a', offer: null } };
  window.dispatchEvent(new Event('online'));
  await vi.waitFor(() => expect(document.querySelector<HTMLButtonElement>('[aria-label="Send follow-up"]')?.disabled).toBe(true));
  expect(document.querySelector('textarea')?.value).toBe(field.value);
  expect(document.querySelector<HTMLButtonElement>('[aria-label="Send follow-up"]')?.disabled).toBe(true);
  expect(fake.requests.filter(({ operation }) => operation === 'MobileRemotePrompt')).toHaveLength(0);
  answers['MobileRemoteControl'] = { agentThreadControl: { thread: 'thread-a', offer } };
  window.dispatchEvent(new Event('online'));
  await vi.waitFor(() => expect(document.querySelector<HTMLButtonElement>('[aria-label="Send follow-up"]')?.disabled).toBe(false));
  expect(document.querySelector('textarea')?.value).toBe(field.value);
});
