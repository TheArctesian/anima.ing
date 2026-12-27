import type { CallResult } from '$lib/agent-threads/live/live.svelte';
import { admit } from '../../composer/attachments/attach';
import { upload, type AttachAct } from '../../composer/run/upload';
import type { NodeCodeApi } from '../api';
import { object, receipt, type Workspace } from '../receipts';

interface Target {
  api: NodeCodeApi;
  device: string;
  workspace: Workspace;
  thread: string | null;
  signal: AbortSignal;
  progress: (text: string) => void;
  current?: () => boolean;
  /** Keep uploaded files eligible for cleanup until the caller verifies the destination. */
  verifyUpload?: () => Promise<void>;
}

function matches(value: unknown, request: string, target: Target) {
  const row = object(value);
  return row?.request === request && row.device === target.device
    && row.workspace === target.workspace.workspace && row.generation === target.workspace.generation;
}

async function part(target: Target, key: string, action: AttachAct): Promise<CallResult> {
  const { api, device, workspace, signal } = target;
  const discard = action.call === 'unattach';
  if (!discard) signal.throwIfAborted();
  const request = crypto.randomUUID();
  const result = await api.submit(device, request, workspace, {
    ...action, thread: key, ...(target.thread === null && action.call === 'attach' ? { draft: true } : {}),
  });
  if (!result.ok || result.value.queueManagedCodeCommand !== request) return { ok: false, words: 'The computer could not accept this file. Check its connection and version.' };
  if (discard) return { ok: true, outcome: { outcome: 'ok' } };
  return awaitReceipt(target, request);
}

async function awaitReceipt(target: Target, request: string): Promise<CallResult> {
  const { api, signal } = target;
  const until = Date.now() + 60_000;
  while (Date.now() < until) {
    await new Promise((resolve) => setTimeout(resolve, 300));
    signal.throwIfAborted();
    const status = await api.receipt(request);
    if (!status.ok) continue;
    if (!matches(status.value.managedCodeCommand, request, target)) break;
    const value = receipt(status.value.managedCodeCommand);
    if (value?.state === 'completed' && value.result?.outcome === 'attached') return { ok: true, outcome: value.result };
    if (value && !['queued', 'offered'].includes(value.state)) break;
  }
  return { ok: false, words: 'The file transfer was not confirmed. Your message was not sent. Try again.' };
}

export async function transfer(target: Target, files: readonly File[]) {
  const key = target.thread ?? crypto.randomUUID();
  const attachments: string[] = [];
  const { taken, refused } = admit([], files);
  if (refused.length) throw new Error(refused[0]?.words);
  const send = (action: AttachAct) => part(target, key, action);
  try {
    for (const { file, mime } of taken) {
      const result = await upload(send, file, mime, {
        partBytes: 32 * 1024,
        gone: () => target.signal.aborted || target.current?.() === false,
        told: (n) => target.progress('Uploading file ' + String(attachments.length + 1) + ' of ' + String(files.length) + ' · ' + String(Math.floor(100 * n / file.size)) + '%'),
      });
      if (result.state === 'dropped' && target.current?.() === false) {
        throw new Error('The session changed during upload. The prompt was not sent. Check the destination and try again.');
      }
      if (result.state !== 'sent') throw new Error(result.state === 'failed' ? result.words : 'Transfer cancelled.');
      attachments.push(result.id);
    }
    target.signal.throwIfAborted();
    if (target.verifyUpload) {
      await target.verifyUpload();
      target.signal.throwIfAborted();
    }
    return { attachments, ...(!target.thread && attachments.length ? { draft: key } : {}) };
  } catch (error) {
    for (const attachment of attachments) void send({ call: 'unattach', attachment }).catch(() => undefined);
    throw error;
  }
}
