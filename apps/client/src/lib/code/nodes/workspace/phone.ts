import type { Conversations } from '../files/conversations';
import type { HubResult } from '$lib/hub/hub';
import type { NodeCodeApi } from '../api';
import { workspaces, type Workspace } from '../receipts';
import { fitsCapacity, inventory, uuid, type Action, type PhoneLabel, type Row } from './records';

export type Program = 'codex' | 'claude_code';
export interface Destination { project?: string; source?: string; device: string; program: Program; name: string }
export interface OpenNode extends Destination { model?: string; conversations?: Conversations; workspace: string; generation: number }
export interface Setup {
  project?: string;
  label?: PhoneLabel;
  api: NodeCodeApi;
  device: string;
  storage: Storage;
  key: string;
  authorize: () => Promise<boolean>;
  connection?: () => Promise<HubResult<null>>;
  progress: (text: string) => void;
  signal: AbortSignal;
}

// UUIDv8. The hub still authorizes every read and mutation by account and device.
export async function projectId(key: string): Promise<string> {
  const bytes = new Uint8Array(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(key)));
  const hex = Array.from(bytes.slice(0, 16), (n) => n.toString(16).padStart(2, '0')).join('');
  return [hex.slice(0, 8), hex.slice(8, 12), '8' + hex.slice(13, 16), 'a' + hex.slice(17, 20), hex.slice(20)].join('-');
}

export class SetupDisconnected extends Error {}

// Only inventory reads and identity-bound lifecycle requests can be replayed.
async function connected<T>(setup: Setup, call: () => Promise<HubResult<T>>): Promise<T> {
  const until = Date.now() + 120000;
  for (;;) {
    setup.signal.throwIfAborted();
    const result = await call();
    if (result.ok) return result.value;
    if (result.error.code !== 'unreachable') throw new Error(result.error.message);
    if (Date.now() >= until) throw new SetupDisconnected('Still offline. Reconnect to continue.');
    setup.progress('Connection lost. Waiting to reconnect…');
    await reconnect(setup, until);
    setup.progress('Reconnecting to your project…');
  }
}

async function reconnect(setup: Setup, until: number) {
  do {
    await new Promise((resolve) => setTimeout(resolve, 2000));
    setup.signal.throwIfAborted();
    if (!setup.connection) return check(setup);
    const answer = await setup.connection();
    if (answer.ok) return;
    if (answer.error.code !== 'unreachable') throw new Error(answer.error.message);
  } while (Date.now() < until);
  throw new SetupDisconnected('Still offline. Reconnect and try this project again.');
}

async function read(setup: Setup) {
  const result = await connected(setup, () => setup.api.workspaceInventory(setup.device));
  const view = inventory(result.managedNodeWorkspaces, setup.device);
  if (!view) throw new Error('Could not verify this computer’s workspace list.');
  if (!view.available) throw new SetupDisconnected('This computer is unavailable. Check its connection and try again.');
  return view;
}

async function check(setup: Setup) {
  setup.signal.throwIfAborted();
  if (!await setup.authorize()) throw new Error('Sign in with the account that started this project.');
  setup.signal.throwIfAborted();
}

async function waitFor<T>(setup: Setup, readValue: () => Promise<T | undefined>): Promise<T> {
  const until = Date.now() + 120000;
  do {
    setup.signal.throwIfAborted();
    const value = await readValue();
    if (value !== undefined) return value;
    await new Promise((resolve) => setTimeout(resolve, 2000));
  } while (Date.now() < until);
  throw new SetupDisconnected('Still waiting for this node. Try again to check the same workspace.');
}

async function provision(setup: Setup, id: string, action: Action, expired?: string): Promise<Row> {
  const { api, device, storage, key } = setup;
  const pending = key + ':' + id + ':' + action.kind;
  const request = expired ? await projectId(JSON.stringify([id, 'after-expiry', expired])) : storage.getItem(pending) ?? (setup.project
    ? await projectId(JSON.stringify([id, action])) : crypto.randomUUID());
  if (!uuid(request)) throw new Error('Invalid workspace request.');
  await check(setup);
  storage.setItem(pending, request);
  if (action.kind === 'prepare') storage.setItem(key, id);
  const reply = await connected(setup, () => api.submitWorkspace(device, request, id, action));
  if (reply.queueManagedWorkspaceRequest !== request) throw new Error('Unexpected workspace receipt.');
  const row = await waitFor(setup, async () => {
    const item = (await read(setup)).rows.find((r) => r.workspace === id && r.request === request);
    return item && !['queued', 'offered'].includes(item.state) ? item : undefined;
  });
  if (row.state !== 'completed' || row.failure) throw new Error(row.failure ?? 'Check workspace delivery before retrying.');
  storage.removeItem(pending);
  return row;
}

export async function current(setup: Setup, id: string, generation: number): Promise<Workspace | undefined> {
  const result = await connected(setup, () => setup.api.workspaces(setup.device));
  const rows = workspaces(result.managedCodeWorkspaces);
  const found = rows?.find((row) => row.workspace === id && row.generation === generation);
  return found?.ready && !found.continuation ? found : undefined;
}

// Only a workspace created by this account's phone flow can be reused automatically.
async function projectRoot(setup: Setup) {
  await check(setup);
  const view = await read(setup);
  setup.signal.throwIfAborted();
  const { id, row: existing } = savedProject(setup, view.rows);
  let row = existing;
  if (row && ['queued', 'offered'].includes(row.state)) {
    row = await waitFor(setup, async () => (await read(setup)).rows.find((r) =>
      r.workspace === id && r.request === row?.request && !['queued', 'offered'].includes(r.state)));
  }
  return { row, id, capacity: view.capacity, expired: setup.label ? view.archived?.get(id) : undefined };
}

// The hub expires only requests that never left the queue. An offered request
// with no receipt is unresolved and must never get another identity here.
async function retryExpired(setup: Setup, row: Row, capacity: Awaited<ReturnType<typeof read>>['capacity']) {
  const { action, phoneProject } = row;
  if (!setup.label || !phoneProject || row.state !== 'expired' || row.failure || row.checkout) return row;
  if (action.kind !== 'prepare' && action.kind !== 'start') return row;
  if (!fitsCapacity(capacity, action)) throw new Error('Wait for free capacity on this computer and try again.');
  setup.progress('Resuming project setup…');
  const retry = action.kind === 'prepare' ? { ...action, phoneProject } : action;
  return provision(setup, row.workspace, retry, row.request);
}

export async function prepare(setup: Setup): Promise<Workspace> {
  const { storage, key, device, api, progress } = setup;
  const root = await projectRoot(setup);
  const { id, capacity } = root;
  let row = root.row && await retryExpired(setup, root.row, capacity);
  if (!row) {
    const action = { kind: 'prepare' as const, storage_bytes: 2 ** 31, ...(setup.label ? { phoneProject: setup.label } : {}) };
    if (!fitsCapacity(capacity, action)) throw new Error('This node needs 2 GiB of workspace storage.');
    progress('Creating your workspace…');
    row = await provision(setup, id, action, root.expired);
  }
  if (canStart(row)) {
    const start = { kind: 'start' as const, generation: row.generation + 1, memory_bytes: 2 ** 30, cpu_millis: 500, tasks: 256 };
    if (!fitsCapacity(capacity, start)) throw new Error('This node needs more free capacity to start Code.');
    progress('Starting your workspace…');
    row = await provision(setup, id, start);
  }
  if (!running(row)) {
    throw new Error('Check the saved project in Manage workspaces before continuing.');
  }
  progress('Connecting to Code…');
  const generation = row.generation;
  const workspace = await waitFor(setup, () => current(setup, id, generation));
  if (workspace.enabled) {
    storage.setItem(key + ':enabled', id);
    return workspace;
  }
  if (storage.getItem(key + ':enabled') === id) throw new Error('Code is disabled. Enable it in Manage workspaces.');
  await check(setup);
  const enabled = await api.enable(device, id, true);
  if (!enabled.ok && enabled.error.code !== 'unreachable') throw new Error(enabled.error.message);
  // If the acknowledgement was lost, check the same generation. Do not
  // repeat an enable that could override a later explicit disable.
  if (!enabled.ok) {
    storage.setItem(key + ':enabled', id);
    setup.progress('Checking whether Code was enabled…');
    await check(setup);
    const observed = await current(setup, id, generation);
    if (!observed?.enabled) throw new Error('Code is disabled. Enable it in Manage workspaces.');
    return observed;
  }
  storage.setItem(key + ':enabled', id);
  return waitFor(setup, async () => {
    const next = await current(setup, id, generation);
    return next?.enabled ? next : undefined;
  });
}

function savedProject(setup: Setup, rows: Row[]) {
  const { storage, key } = setup;
  if (setup.project) return linkedProject(setup, rows, setup.project);
  const saved = storage.getItem(key);
  let row = rows.find((item) => item.workspace === saved);
  const fresh = !saved || row?.phase === 'deleted';
  const id = fresh ? crypto.randomUUID() : saved;
  if (!uuid(id)) throw new Error('Invalid saved workspace.');
  if (fresh) row = undefined;
  if (!row && !fresh && !storage.getItem(key + ':' + id + ':prepare')) {
    throw new Error('The saved workspace is missing. Check Manage workspaces.');
  }
  return { id, row };
}

function linkedProject(setup: Setup, rows: Row[], fallback: string) {
  const { storage, key, label } = setup;
  const row = rows.find(({ phoneProject: known }) => known && label && known.name === label.name
    && known.program === label.program && known.source === label.source);
  if (!row && rows.some((item) => item.workspace === fallback)) throw new Error('This workspace belongs to another project.');
  const id = row?.workspace ?? fallback;
  if (row && storage.getItem(key) !== id && row.phase === 'running') storage.setItem(key + ':enabled', id);
  return { row, id };
}

function canStart(row: Row): row is Row & { generation: number; phase: 'prepared' | 'stopped' } {
  return row.state === 'completed' && !row.failure && !row.checkout && row.generation !== null
    && (row.phase === 'prepared' || row.phase === 'stopped');
}

function running(row: Row): row is Row & { generation: number } {
  return row.state === 'completed' && row.phase === 'running' && !!row.generation && !row.failure && !row.checkout;
}
