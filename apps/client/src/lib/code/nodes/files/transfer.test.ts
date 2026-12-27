import { expect, it, vi } from 'vitest';
import { fakeHub } from '$lib/devices/hub.fixture';
import { nodeCodeApi } from '../api';
import { transfer } from './transfer';
import { workspaces } from '../receipts';
import { NodeSession } from '../session.svelte';

const workspace = { workspace: crypto.randomUUID(), generation: 2, enabled: true, ready: true };
const device = crypto.randomUUID();

function fixture() {
  const api = nodeCodeApi(fakeHub({ CodeNodeSubmit: { queueManagedCodeCommand: 'queued' } }).hub);
  const submit = vi.spyOn(api, 'submit').mockImplementation(async (_, request) => ({
    ok: true, value: { queueManagedCodeCommand: request },
  }));
  const controller = new AbortController();
  const target = { api, device, workspace, thread: null, signal: controller.signal, progress: vi.fn() };
  const id = crypto.randomUUID();
  const response = (received: number) => async (request: string) => ({
    ok: true as const, value: { managedCodeCommand: { request, device, workspace: workspace.workspace, generation: workspace.generation, state: 'completed', result: { outcome: 'attached', id, received } } },
  });
  const receipt = vi.spyOn(api, 'receipt');
  const file = new File([new Uint8Array(32770)], 'notes.txt', { type: 'text/plain' });
  return { api, target, id, controller, submit, receipt, response, file };
}

it('binds all managed parts to a single draft and verifies each offset', async () => {
  const { target, submit, id, receipt, response, file } = fixture();
  receipt.mockImplementationOnce(response(32768)).mockImplementationOnce(response(32770));
  const result = await transfer(target, [file]);
  expect(result.attachments).toEqual([id]);
  expect(submit.mock.calls[0]?.[3]).toMatchObject({ call: 'attach', thread: result.draft, draft: true });
  expect(submit.mock.calls[1]?.[3]).toMatchObject({ call: 'attach_more', thread: result.draft, attachment: id });
  expect(target.progress).toHaveBeenLastCalledWith('Uploading file 1 of 1 · 100%');
});

it('discards a mismatched receipt in the original conversation', async () => {
  const { target, submit, receipt, response, file, id } = fixture();
  receipt.mockImplementationOnce(response(1));
  const thread = crypto.randomUUID();
  await expect(transfer({ ...target, thread }, [file])).rejects.toThrow(/whole/);
  expect(submit.mock.calls[1]?.[3]).toEqual({ call: 'unattach', thread, attachment: id });
});

it('never starts sending after navigation', async () => {
  const { target, controller, submit, file } = fixture();
  controller.abort();
  await expect(transfer(target, [file])).rejects.toThrow();
  expect(submit).not.toHaveBeenCalled();
});

it('recovers only the current active session on a fresh phone', () => {
  const { api } = fixture();
  const session = new NodeSession(api, null, 'unused');
  const request = crypto.randomUUID();
  for (const pending of [true, false]) {
    const row = workspaces([{ ...workspace, session: { request, program: 'codex', pending } }])?.[0];
    if (!row) throw new Error('Missing workspace');
    expect(session.thread(device, row)).toBe(pending ? null : request);
  }
});

it('restores files only after a confirmed refusal and drops them after success', async () => {
  const { Conversations } = await import('./conversations');
  const chats = new Conversations();
  const draft = chats.forThread(device, workspace.workspace, 2, 'agent');
  const { file } = fixture();
  draft.queued('start', 'message', [file]);
  draft.restore({ start: { state: 'unresolved', result: null } });
  expect(draft.text).toBe('');
  draft.restore({ start: { state: 'expired', result: null } });
  expect(draft.text).toBe('message');
  expect(draft.files.files).toEqual([file]);
  draft.queued('again', 'message', [file]);
  chats.settle({ again: { state: 'completed', result: { outcome: 'ok' } } });
  expect(draft.held).toBeNull();
});

it('rejects an attachment receipt from a different workspace generation', async () => {
  const { target, receipt, response, file } = fixture();
  receipt.mockImplementationOnce(async (request) => {
    const reply = await response(32768)(request);
    reply.value.managedCodeCommand.generation++;
    return reply;
  });
  await expect(transfer(target, [file])).rejects.toThrow(/not confirmed/);
});

it('discards the uploaded file if the destination changes before its receipt', async () => {
  const { target, submit, id, receipt, response } = fixture();
  let active = true;
  receipt.mockImplementationOnce(async request => {
    active = false;
    return response(1)(request);
  });
  const file = new File(['a'], 'a.txt', { type: 'text/plain' });
  await expect(transfer({ ...target, current: () => active }, [file])).rejects.toThrow('The session changed during upload');
  expect(submit).toHaveBeenCalledTimes(2);
  expect(submit.mock.calls[1]?.[3]).toMatchObject({ call: 'unattach', attachment: id });
});
