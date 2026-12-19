// @vitest-environment jsdom
import { rememberModel } from "./preference/model";
import { mount, unmount } from 'svelte';
import { afterEach, expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import type { Hub } from '$lib/hub/hub';
import { device, workspace, key, start, record, phoneFixture } from './recovery/phone.fixture';
import { recoveryScope } from '../../mobile/remote/recovery';
import { remoteCodeApi } from '../../mobile/api';
import PhoneProject from './PhoneProject.svelte';
import { prepare, projectId } from './phone';

let hub: Hub;
vi.mock('$lib/hub/context', () => ({ useHub: () => hub }));
let app: ReturnType<typeof mount> | undefined;
afterEach(async () => {
  if (app) await unmount(app);
  app = undefined;
  localStorage.clear();
});

function fixture(...args: Parameters<typeof phoneFixture>) {
  const result = phoneFixture(...args);
  hub = result.mock.hub;
  return result;
}

it('provisions once, enables only the new workspace and reuses it', async () => {
  const { setup, rows, offers } = fixture(false);
  localStorage.clear();
  rows.length = 0;
  const actions: string[] = [];
  vi.spyOn(setup.api, 'submitWorkspace').mockImplementation(async (_, request, id, action) => {
    actions.push(action.kind);
    rows[0] = record(id, request, action);
    offers[0] = { workspace: id, generation: 1, enabled: false, ready: true };
    return { ok: true, value: { queueManagedWorkspaceRequest: request } };
  });
  vi.spyOn(setup.api, 'enable').mockImplementation(async (_, id) => {
    actions.push('enable');
    offers[0] = { workspace: id, generation: 1, enabled: true, ready: true };
    return { ok: true, value: { setManagedCodeWorkspaceEnabled: true } };
  });
  const first = await prepare(setup);
  expect(first.enabled).toBe(true);
  expect(await prepare(setup)).toEqual(first);
  expect(actions).toEqual(['prepare', 'start', 'enable']);
});

it('does not override a disabled workspace', async () => {
  const { setup, mock } = fixture(false);
  await expect(prepare(setup)).rejects.toThrow('disabled');
  expect(mock.requests.some((item) => item.operation === 'CodeNodeEnable')).toBe(false);
});

it.each(['existing', 'approval', 'cancelled', 'changed'])('checks provider before sending the first task (%s)', async (mode) => {
  const { mock, offers } = fixture();
  const open = vi.fn();
  const scope = recoveryScope(hub.address.http, 'person', remoteCodeApi(hub));
  app = mount(PhoneProject, { target: document.body, props: {
    target: { device, name: 'Node', program: 'codex' }, task: 'Build a clock', scope, cancel: vi.fn(), open,
  } });
  const login = 'CodeNodeProviderLogin';
  await vi.waitFor(() => expect(mock.listeners(login)).toBe(1));
  expect(mock.subscriptions[0]?.variables).toMatchObject({ device, workspace, provider: 'codex-auto' });
  const commands = () => mock.requests.filter((item) => item.operation === 'CodeNodeSubmit');
  if (mode !== 'existing') {
    mock.push(login, { managedCodeProviderLogin: { state: 'challenge', verification_url: 'https://auth.openai.com/codex/device', code: 'TEST-123' } });
    await vi.waitFor(() => expect(document.body.textContent).toContain('TEST-123'));
  }
  expect(commands()).toHaveLength(0);
  if (mode === 'cancelled') {
    mock.push(login, { managedCodeProviderLogin: { state: 'cancelled' } });
    expect(mock.listeners(login)).toBe(0);
  }
  if (mode === 'changed') offers.splice(0, 1);
  mock.push(login, { managedCodeProviderLogin: { state: 'succeeded' } });
  if (mode === 'changed') {
    await vi.waitFor(() => expect(document.body.textContent).toContain('Workspace access changed'));
    expect(commands()).toHaveLength(0);
    return;
  }
  if (mode !== 'cancelled') {
    await vi.waitFor(() => expect(open).toHaveBeenCalledOnce());
    expect(commands()[0]?.variables).toMatchObject({ device, input: { workspace, action: { mode: 'ask', prompt: 'Build a clock' } } });
  }
  expect(commands()).toHaveLength(mode === 'cancelled' ? 0 : 1);
  expect(JSON.stringify(localStorage)).not.toMatch(/TEST-123|Build a clock/);
});

it.each([
  ['node-a', 'codex'], ['node-b', 'codex'],
  ['node-a', 'claude_code'], ['node-b', 'claude_code'],
] as const)('starts on %s with the selected shared %s sign-in', async (name, program) => {
  const device = crypto.randomUUID();
  const { mock, offers } = fixture(true, device);
  const open = vi.fn();
  const scope = recoveryScope(hub.address.http, 'person', remoteCodeApi(hub));
  const source = crypto.randomUUID();
  const id = 'anima.phone.workspace:' + JSON.stringify([hub.address.http, 'person', device, program, source]);
  localStorage.setItem(id, workspace);
  app = mount(PhoneProject, { target: document.body, props: {
    target: { device, name, program, source }, task: 'Start a timer', scope, cancel: vi.fn(), open,
  } });
  await vi.waitFor(() => expect(mock.listeners('CodeNodeProviderLogin')).toBe(1));
  expect(mock.subscriptions[0]?.variables).toMatchObject({
    device, workspace, provider: (program === 'codex' ? 'codex' : 'claude') + '-direct:' + source,
  });
  expect(mock.requests.some((item) => item.operation === 'CodeNodeSubmit')).toBe(false);
  if (name === 'node-b') {
    mock.push('CodeNodeProviderLogin', { managedCodeProviderLogin: { state: 'failed' } });
    await vi.waitFor(() => expect(document.body.textContent).toContain('Retry shared sign-in'));
    const retry = Array.from(document.querySelectorAll('button')).find((button) => button.textContent === 'Retry shared sign-in');
    expect(retry).toBeDefined();
    retry?.click();
    await vi.waitFor(() => expect(mock.listeners('CodeNodeProviderLogin')).toBe(1));
    expect(mock.subscriptions[1]?.variables).toEqual(mock.subscriptions[0]?.variables);
    expect(mock.requests.some((item) => item.operation === 'CodeNodeSubmit')).toBe(false);
  }
  Object.assign(offers[0] ?? {}, { sharing: { [program]: {
    source, available: true, expiresAt: new Date(Date.now() + 3600000).toISOString(),
  } } });
  mock.push('CodeNodeProviderLogin', { managedCodeProviderLogin: { state: 'succeeded' } });
  await vi.waitFor(() => expect(open).toHaveBeenCalledOnce());
  expect(mock.requests.filter((item) => item.operation === 'CodeNodeSubmit')).toHaveLength(1);
});

it('recovers the account project on a fresh phone and honors disabled access', async () => {
  const { setup, rows, offers } = fixture();
  localStorage.clear();
  setup.label = { name: 'Clock', program: 'codex' };
  setup.project = crypto.randomUUID();
  if (!rows[0] || !offers[0]) throw new Error('Missing fixture');
  Object.assign(rows[0], { phoneProject: setup.label });
  expect((await prepare(setup)).workspace).toBe(workspace);
  localStorage.clear();
  offers[0].enabled = false;
  await expect(prepare(setup)).rejects.toThrow('disabled');
});

it('keeps the same workspace across a stopped generation', async () => {
  const { setup, rows, offers } = fixture();
  const row = rows[0];
  const offer = offers[0];
  if (!row || !offer) throw new Error('Missing fixture');
  row.receipt.result.phase = 'stopped';
  row.action.kind = 'stop';
  const submit = vi.spyOn(setup.api, 'submitWorkspace').mockImplementation(async (_, request, id, action) => {
    expect(id).toBe(workspace);
    expect(action).toMatchObject({ kind: 'start', generation: 2 });
    rows[0] = record(id, request, action);
    rows[0].receipt.result.generation = 2;
    offer.generation = 2;
    return { ok: true, value: { queueManagedWorkspaceRequest: request } };
  });
  expect((await prepare(setup)).generation).toBe(2);
  expect(submit).toHaveBeenCalledOnce();
});

it('checks the owner after connection loss before reading the same pending project', async () => {
  const { setup } = fixture();
  const read = vi.spyOn(setup.api, 'workspaceInventory');
  read.mockResolvedValueOnce({ ok: false, error: { code: 'unreachable', message: 'offline' } });
  const connection = vi.fn(async () => ({ ok: true as const, value: null }));
  const result = await prepare({ ...setup, connection });
  expect(connection).toHaveBeenCalledOnce();
  expect(result.workspace).toBe(workspace);
  expect(read).toHaveBeenCalledTimes(2);
});

it('opens an existing conversation without copying a sign-in or submitting a prompt', async () => {
  const { mock, offers } = fixture();
  const open = vi.fn();
  const scope = recoveryScope(hub.address.http, 'person', remoteCodeApi(hub));
  Object.assign(offers[0] ?? {}, { session: { program: 'codex', request: crypto.randomUUID(), pending: false } });
  app = mount(PhoneProject, { target: document.body, props: {
    target: { device, program: 'codex', name: 'Node A' }, task: '', scope, open, cancel: vi.fn(),
  } });
  await vi.waitFor(() => expect(open).toHaveBeenCalledOnce());
  expect(mock.requests.some((item) => item.operation === 'CodeNodeSubmit')).toBe(false);
  expect(mock.subscriptions).toHaveLength(0);
});

it('retains unsent drafts per conversation and erases them on account change', () => {
  fixture();
  const scope = recoveryScope(hub.address.http, 'person', remoteCodeApi(hub));
  const drafts = scope.conversations;
  const first = drafts.forThread(device, workspace, 1, 'thread');
  first.text = 'message';
  first.files.files = [new File(['hello'], 'example.txt')];
  expect(drafts.forThread(device, workspace, 1, 'thread')).toBe(first);
  expect(drafts.forThread(device, workspace, 2, 'thread').text).toBe('');
  expect(drafts.forThread(device, workspace, 1, 'other').files.files).toHaveLength(0);
  scope.close();
  expect(first.text).toBe('');
  expect(first.files.files).toHaveLength(0);
});

it.each(['expired', 'unresolved', 'revoked'])('retries only an undelivered project start (%s)', async (state) => {
  const { setup, rows } = fixture();
  const request = crypto.randomUUID();
  const phoneProject = { name: 'Calendar', program: 'codex' as const };
  setup.project = workspace;
  setup.label = phoneProject;
  const restore = () => {
    localStorage.clear();
    localStorage.setItem(key + ':' + workspace + ':start', request);
    rows[0] = Object.assign(record(workspace, request, start), { state, phoneProject, receipt: null });
  };
  restore();
  const sent = vi.spyOn(setup.api, 'submitWorkspace').mockImplementation(async (_, next, id, action) => {
    rows[0] = Object.assign(record(id, next, action), { phoneProject });
    return { ok: true, value: { queueManagedWorkspaceRequest: next } };
  });
  if (state !== 'expired') {
    await expect(prepare(setup)).rejects.toThrow('Manage workspaces');
    expect(sent).not.toHaveBeenCalled();
    return;
  }
  await prepare(setup);
  const next = sent.mock.calls[0]?.[1];
  expect(next).not.toBe(request);
  expect(sent).toHaveBeenCalledWith(device, next, workspace, start);
  restore();
  await prepare(setup);
  expect(sent.mock.calls[1]?.[1]).toBe(next);
});

it.each([true, false])('keeps the shared source after prepare expiry (archived=%s)', async (archived) => {
  const { setup, rows } = fixture();
  const phoneProject = { name: 'Clock', program: 'claude_code' as const, source: crypto.randomUUID() };
  const action = { kind: 'prepare', storage_bytes: 2 ** 31 };
  const expired = crypto.randomUUID();
  if (archived) {
    localStorage.clear();
    rows.length = 0;
    vi.spyOn(setup.api, 'workspaceInventory').mockResolvedValueOnce({ ok: true, value: {
      managedNodeWorkspaces: { device, available: true, workspaces: [], archived: [{ workspace, request: expired }] },
    } });
  } else rows[0] = Object.assign(record(workspace, expired, action), { state: 'expired', phoneProject, receipt: null });
  const sent = vi.spyOn(setup.api, 'submitWorkspace').mockImplementation(async (_, next, id, submitted) => {
    rows[0] = Object.assign(record(id, next, submitted), { phoneProject });
    return { ok: true, value: { queueManagedWorkspaceRequest: next } };
  });
  await prepare({ ...setup, project: workspace, label: phoneProject });
  expect(sent.mock.calls.map((call) => call[3])).toEqual([{ ...action, phoneProject }, start]);
  expect(sent.mock.calls[0]?.[1]).toBe(await projectId(JSON.stringify([workspace, 'after-expiry', expired])));
});

it('rechecks the same computer exactly once on reconnect and stops before provider approval', async () => {
  const { rows } = fixture();
  const inventory = { device, available: false, workspaces: rows };
  const next = fakeHub({
    MobileRemoteOperator: { me: { id: 'person' } },
    CodeWorkspaceInventory: { managedNodeWorkspaces: inventory },
    CodeNodeWorkspaces: { managedCodeWorkspaces: [{ workspace, generation: 1, enabled: true, ready: true }] },
  });
  hub = next.hub;
  const scope = recoveryScope(hub.address.http, 'person', remoteCodeApi(hub));
  app = mount(PhoneProject, { target: document.body, props: {
    target: { device, program: 'codex', name: 'Node A' }, task: 'Draft', scope, open: vi.fn(), cancel: vi.fn(),
  } });
  await vi.waitFor(() => expect(document.body.textContent).toContain('Retry connection'));
  inventory.available = true;
  window.dispatchEvent(new Event('online'));
  window.dispatchEvent(new Event('online'));
  await vi.waitFor(() => expect(next.listeners('CodeNodeProviderLogin')).toBe(1));
  expect(next.requests.filter((r) => r.operation === 'CodeWorkspaceInventory')).toHaveLength(2);
  expect(next.requests.some((r) => r.operation === 'CodeNodeSubmit')).toBe(false);
});

it.each(['', 'Build a clock'])('keeps the workspace runtime through project handoff without vendor login (%s)', async (task) => {
  const { mock } = fixture();
  const open = vi.fn();
  const scope = recoveryScope(hub.address.http, 'person', remoteCodeApi(hub));
  const target = { device, name: 'Node', program: 'codex' as const };
  const model = '@ollama/gemma4:26b';
  rememberModel(scope, target, model);
  app = mount(PhoneProject, { target: document.body, props: { target, task, scope, cancel: vi.fn(), open } });
  await vi.waitFor(() => expect(open).toHaveBeenCalledWith(expect.objectContaining({ model, program: 'codex' }), !!task));
  expect(mock.subscriptions).toHaveLength(0);
  const submissions = mock.requests.filter((item) => item.operation === 'CodeNodeSubmit');
  if (task) expect(submissions[0]?.variables).toMatchObject({ device, input: { workspace, action: { model, program: 'codex', mode: 'ask' } } });
  else expect(submissions).toHaveLength(0);
});

it.each([true, false])('checks a lost enable reply without repeating the write (enabled %s)', async (enabled) => {
  const { setup, offers } = fixture(false);
  localStorage.removeItem(key + ':enabled');
  const enable = vi.spyOn(setup.api, 'enable').mockImplementation(async () => {
    Object.assign(offers[0] ?? {}, { enabled });
    return { ok: false, error: { code: 'unreachable', message: 'offline' } };
  });
  if (enabled) expect((await prepare(setup)).enabled).toBe(true);
  else await expect(prepare(setup)).rejects.toThrow('Code is disabled');
  expect(enable).toHaveBeenCalledOnce();
});

it('does not send a shared prompt if a success event is followed by a missing grant', async () => {
  const { mock } = fixture();
  const source = crypto.randomUUID();
  localStorage.setItem('anima.phone.workspace:' + JSON.stringify([hub.address.http, 'person', device, 'codex', source]), workspace);
  const scope = recoveryScope(hub.address.http, 'person', remoteCodeApi(hub));
  app = mount(PhoneProject, { target: document.body, props: {
    target: { device, name: 'Node', program: 'codex', source }, task: 'Private draft', scope, cancel: vi.fn(), open: vi.fn(),
  } });
  await vi.waitFor(() => expect(mock.listeners('CodeNodeProviderLogin')).toBe(1));
  mock.push('CodeNodeProviderLogin', { managedCodeProviderLogin: { state: 'succeeded' } });
  await vi.waitFor(() => expect(document.body.textContent).toContain('Sign-in access changed'));
  expect(mock.requests.some((item) => item.operation === 'CodeNodeSubmit')).toBe(false);
});
