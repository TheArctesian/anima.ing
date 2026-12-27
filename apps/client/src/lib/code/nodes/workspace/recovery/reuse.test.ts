// @vitest-environment jsdom
import { mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import type { Hub } from '$lib/hub/hub';
import { recoveryScope } from '../../../mobile/remote/recovery';
import { remoteCodeApi } from '../../../mobile/api';
import { asking } from '../../../terms/gate.svelte';
import PhoneProject from '../PhoneProject.svelte';

let hub: Hub;
vi.mock('$lib/hub/context', () => ({ useHub: () => hub }));
let app: ReturnType<typeof mount> | undefined;

afterEach(async () => {
  asking.question?.done(false);
  if (app) await unmount(app);
  app = undefined;
  localStorage.clear();
});

function start(program: 'codex' | 'claude_code', state: 'ready' | 'expired' | 'denied' | 'changed' | 'other' | 'resumed') {
  const device = crypto.randomUUID();
  const workspace = crypto.randomUUID();
  const source = crypto.randomUUID();
  const target = { device, program, source, name: 'Node', project: 'Clock' };
  const phoneProject = { name: target.project, program, source };
  const workspaces = [{
    workspace, phoneProject, state: 'completed', request: crypto.randomUUID(),
    action: { kind: 'start', generation: 1, memory_bytes: 2 ** 30, cpu_millis: 500, tasks: 256 },
    receipt: { failure: null, result: { workspace, generation: 1, phase: 'running', storageBytes: 2 ** 31 } },
  }];
  const grant = { source: state === 'changed' ? crypto.randomUUID() : source, available: state !== 'denied',
    expiresAt: new Date(Date.now() + (state === 'expired' ? -1 : 3600000)).toISOString() };
  const row = { workspace, generation: 1, ready: true, enabled: true, sharing: { [program]: grant },
    session: state === 'other' || state === 'resumed'
      ? { request: crypto.randomUUID(), program: state === 'other' ? 'claude_code' : program, pending: false } : null };
  const operator = { id: 'person' };
  const terms = { program, revision: 'test', confirmedAt: null };
  const attachment = crypto.randomUUID();
  const mock = fakeHub({
    AgentTermsOnDevice: { agentTerms: [terms], device: { name: 'Node' } },
    AgentTermsAnswer: { answerAgentTerms: terms },
    CodeNodeReceipt: { get managedCodeCommand() {
      grant.available = false;
      return { device, workspace, generation: 1, request: mock.requests.at(-1)?.variables['request'],
        state: 'completed', result: { outcome: 'attached', id: attachment, received: 1 } };
    } },
    MobileRemoteOperator: { me: operator },
    CodeWorkspaceInventory: { managedNodeWorkspaces: { device, available: true, workspaces } },
    CodeNodeWorkspaces: { managedCodeWorkspaces: [row] },
    CodeNodeSubmit: { get queueManagedCodeCommand(): string {
      const input = mock.requests.at(-1)?.variables['input'] as { request: string };
      return input.request;
    } },
  });
  hub = mock.hub;
  const scope = recoveryScope(hub.address.http, 'person', remoteCodeApi(hub));
  const open = vi.fn();
  app = mount(PhoneProject, { target: document.body, props: {
    target, task: 'Start a timer', scope, cancel: vi.fn(), open,
  } });
  return { mock, open, row, scope, attachment, operator, grant, sent: () => mock.requests.filter((item) => item.operation === 'CodeNodeSubmit') };
}

it.each(['codex', 'claude_code'] as const)('reuses the matching live %s grant from a fresh phone', async (program) => {
  const { mock, open, sent } = start(program, 'ready');
  await vi.waitFor(() => expect(open).toHaveBeenCalledOnce());
  expect(sent()).toHaveLength(1);
  expect(mock.subscriptions).toHaveLength(0);
});

it.each(['expired', 'denied'] as const)('requests fresh authorization when a grant is %s', async (state) => {
  const { mock, sent } = start('codex', state);
  await vi.waitFor(() => expect(mock.listeners('CodeNodeProviderLogin')).toBe(1));
  expect(sent()).toHaveLength(0);
});

it.each(['changed', 'other'] as const)('blocks a mismatched provider or source (%s)', async (state) => {
  const { mock, sent } = start('codex', state);
  await vi.waitFor(() => expect(document.body.textContent).toContain('different sign-in or provider'));
  expect(sent()).toHaveLength(0);
  expect(mock.subscriptions).toHaveLength(0);
});

async function answer(confirm: boolean, change: () => void) {
  await vi.waitFor(() => expect(asking.question).not.toBeNull());
  const question = asking.question;
  if (!question) throw new Error('Missing terms question');
  change();
  expect(await question.answer(confirm)).toBeNull();
  question.done(confirm);
}

it('rechecks the active conversation after confirming agent terms', async () => {
  const { row, sent, open } = start('claude_code', 'resumed');
  await answer(true, () => {
    if (!row.session) throw new Error('Missing active session');
    row.session.request = crypto.randomUUID();
  });
  await vi.waitFor(() => expect(document.body.textContent).toContain('conversation changed'));
  expect(sent()).toHaveLength(0);
  expect(open).not.toHaveBeenCalled();
});

it('releases the temporary attachment if the grant disappears during upload', async () => {
  const { scope, sent, open, attachment } = start('codex', 'ready');
  const file = new File(['x'], 'note.txt', { type: 'text/plain' });
  scope.files.files = [file];
  await answer(true, () => expect(sent()).toHaveLength(0));
  await vi.waitFor(() => expect(document.body.textContent).toContain('Sign-in access changed'));
  const actions = sent().map(item => (item.variables['input'] as { action: { thread: string } }).action);
  expect(actions).toEqual([
    expect.objectContaining({ call: 'attach', draft: true }),
    { call: 'unattach', attachment, thread: actions[0]?.thread },
  ]);
  expect(scope.files.files[0]).toBe(file);
  expect(open).not.toHaveBeenCalled();
});

it.each(['decline', 'revoked', 'account'] as const)('does not upload the first file after %s during terms', async state => {
  const { scope, sent, open, grant, operator } = start('codex', 'ready');
  const file = new File(['x'], 'note.txt', { type: 'text/plain' });
  scope.files.files = [file];
  await answer(state !== 'decline', () => {
    if (state === 'revoked') grant.available = false;
    if (state === 'account') operator.id = 'another-person';
  });
  const words = { decline: 'Nothing was sent', revoked: 'Sign-in access changed', account: 'Your account changed' };
  await vi.waitFor(() => expect(document.body.textContent).toContain(words[state]));
  expect(sent()).toHaveLength(0);
  expect(open).not.toHaveBeenCalled();
  if (state !== 'account') expect(scope.files.files[0]).toBe(file);
});

it('sends once to the confirmed session when its owner and access still match', async () => {
  const { row, sent, open } = start('claude_code', 'resumed');
  await answer(true, () => expect(sent()).toHaveLength(0));
  await vi.waitFor(() => expect(open).toHaveBeenCalledOnce());
  expect(sent()).toHaveLength(1);
  expect(sent()[0]?.variables['input']).toMatchObject({
    action: { call: 'send', thread: row.session?.request, text: 'Start a timer' },
  });
});
