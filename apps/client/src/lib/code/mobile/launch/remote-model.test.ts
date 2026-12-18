// @vitest-environment jsdom
import { flushSync, mount, unmount } from 'svelte';
import { beforeEach, expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { installAnimations } from '$lib/forms/animations.fixture';
import MobileCode from '../MobileCode.svelte';
import { button, fill, selectSupervised } from '../remote/write.fixture';

beforeEach(installAnimations);
const target = { device: 'd', project: 'p', folder: '/work/project', program: 'codex', expiresAt: '2099-01-01T00:00:00Z' };
const mock = fakeHub({
  MobileRemoteOperator: { me: { id: 'operator-a' } },
  MobileThreadInbox: { agentThreads: { nodes: [], pageInfo: { hasNextPage: false } } },
  MobileRemoteTargets: { agentThreadStartTargets: [target] },
  MobileRemoteModels: { agentThreadLocalModels: ['@ollama/fixture:7b', '@lmstudio/other', '@ollama/invalid id', '@local/8080/org/model', '@local/1234/invalid'] },
  MobileRemoteStart: { code: 'unreachable', message: 'The response was lost.' },
});
vi.mock('$app/state', () => ({ page: { url: new URL('https://hub.test/code?new') } }));
vi.mock('$lib/hub/context', () => ({ useHub: () => mock.hub }));

it('keeps the supervised remote model on retries and blocks incomplete local selections', async () => {
  const app = mount(MobileCode, { target: document.body });
  try {
    await vi.waitFor(() => button('Project and access'));
    button('Project and access').click();
    await vi.waitFor(() => expect(document.querySelector('.targets')?.textContent).toContain(target.folder));
    selectSupervised();
    fill('Read the file');
    flushSync(() => button('Ollama').click());
    expect(button('Start thread').disabled).toBe(true);
    const field = document.querySelector<HTMLInputElement>('input[autocapitalize="off"]') ?? expect.fail('missing model ID');
    field.value = 'gemma4:26b';
    flushSync(() => field.dispatchEvent(new Event('input', { bubbles: true })));
    expect(button('Start thread').disabled).toBe(false);
    button('Start thread').click();
    await vi.waitFor(() => button('Retry same start'));
    button('Retry same start').click();
    const starts = () => mock.requests.filter((r) => r.operation === 'MobileRemoteStart').map((r) => r.variables['input']);
    await vi.waitFor(() => expect(starts()).toHaveLength(2));
    expect(starts()[0]).toMatchObject({ access: 'local_ask', localModel: '@ollama/gemma4:26b', program: 'codex' });
    expect(starts()[1]).toEqual(starts()[0]);
  } finally {
    await unmount(app);
    localStorage.clear();
  }
});


it.each([
  ['Ollama', 'fixture:7b', '@ollama/fixture:7b'],
  ['Custom', '8080/org/model', '@local/8080/org/model'],
] as const)('selects a shared %s model without typing its ID', async (runtime, label, localModel) => {
  const app = mount(MobileCode, { target: document.body });
  try {
    await vi.waitFor(() => button('Project and access'));
    button('Project and access').click();
    await vi.waitFor(() => expect(document.querySelector('.targets')?.textContent).toContain(target.folder));
    selectSupervised();
    fill('Read the file');
    flushSync(() => document.querySelector<HTMLElement>('details summary')?.click());
    await vi.waitFor(() => button('@lmstudio/other'));
    expect(mock.requests).toContainEqual({ operation: 'MobileRemoteModels', variables: { device: 'd' } });
    flushSync(() => button(runtime).click());
    expect(document.body.textContent).not.toContain('other');
    expect(document.body.textContent).not.toContain('invalid');
    flushSync(() => button(label).click());
    button('Start thread').click();
    await vi.waitFor(() => expect(mock.requests.at(-1)?.variables['input']).toMatchObject({
      device: 'd', access: 'local_ask', localModel,
    }));
  } finally {
    await unmount(app);
    localStorage.clear();
  }
});
