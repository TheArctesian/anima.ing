import { it, expect, vi } from 'vitest';
import type { AgentThreadPartInput } from '$lib/hub/generated/graphql';
import { withNativeFiles } from './native';

const accepted = { ok: true as const, value: true };
const make = (size: number) => new File([new Uint8Array(size)], 'example.txt', { type: 'text/plain' });
const transfer = (files: File[]) => ({ active: () => true, progress: vi.fn(), files });

it('TH232 stages ordered native file parts and references one batch on the actual prompt', async () => {
  const parts: AgentThreadPartInput[] = [];
  const draft = transfer([make(384 * 1024 + 1), make(2)]);
  const submit = vi.fn().mockResolvedValue(accepted);
  const result = await withNativeFiles(async (input) => {
    expect(submit).not.toHaveBeenCalled();
    parts.push(input);
    return accepted;
  }, draft, submit);
  expect(result.ok).toBe(true);
  expect(parts.map(({ part, total, offset }) => [part, total, offset])).toEqual([[0, 3, 0], [1, 3, 393216], [2, 3, 0]]);
  expect(new Set(parts.map((item) => item.batch)).size).toBe(1);
  expect(parts[1]?.bytes).toBe('AA==');
  expect(submit).toHaveBeenCalledWith({ files: parts[0]?.batch });
  expect(draft.progress).toHaveBeenLastCalledWith('');
});

it('TH232 never submits text alone on interrupted, oversized or signed-out uploads', async () => {
  const submit = vi.fn().mockResolvedValue(accepted);
  const draft = transfer([make(10)]);
  await withNativeFiles(async () => ({ ok: true, value: false }), draft, submit);
  await withNativeFiles(async () => {
    draft.active = () => false;
    return accepted;
  }, draft, submit);
  const upload = vi.fn().mockResolvedValue(accepted);
  await withNativeFiles(upload, transfer(Array.from({ length: 33 }, () => make(1))), submit);
  expect(upload).not.toHaveBeenCalled();
  expect(submit).not.toHaveBeenCalled();
  expect(draft.files).toHaveLength(1);
  await withNativeFiles(upload, undefined, submit);
  expect(submit).toHaveBeenCalledWith({});
});

it('TH232 retries a lost response with the same staged batch only for that command', async () => {
  const draft = transfer([make(3)]);
  const parts: AgentThreadPartInput[] = [];
  const upload = async (input: AgentThreadPartInput) => { parts.push(input); return accepted; };
  const submit = vi.fn().mockResolvedValueOnce({ ok: false, error: { code: 'INTERNAL', message: 'Missing receipt' } })
    .mockResolvedValue(accepted);
  expect((await withNativeFiles(upload, draft, submit)).ok).toBe(false);
  expect(await withNativeFiles(upload, draft, submit)).toEqual(accepted);
  expect(parts).toHaveLength(1);
  expect(submit).toHaveBeenNthCalledWith(1, { files: parts[0]?.batch });
  expect(submit).toHaveBeenNthCalledWith(2, { files: parts[0]?.batch });

  // A new Send can use the very same File handles but needs its own batch.
  await withNativeFiles(upload, transfer(draft.files), submit);
  expect(parts).toHaveLength(2);
  expect(parts[1]?.batch).not.toBe(parts[0]?.batch);
  expect(submit).toHaveBeenNthCalledWith(3, { files: parts[1]?.batch });
});

it('TH232 restages from the first part after an interrupted upload', async () => {
  const draft = transfer([make(2), make(3)]);
  const parts: AgentThreadPartInput[] = [];
  const submit = vi.fn().mockResolvedValue(accepted);
  const upload = async (input: AgentThreadPartInput) => {
    parts.push(input);
    return { ok: true as const, value: parts.length !== 2 };
  };
  expect((await withNativeFiles(upload, draft, submit)).ok).toBe(false);
  expect(submit).not.toHaveBeenCalled();
  await withNativeFiles(upload, draft, submit);
  expect(parts.map(part => part.part)).toEqual([0, 1, 0, 1]);
  expect(parts[2]?.batch).not.toBe(parts[0]?.batch);
  expect(submit).toHaveBeenCalledExactlyOnceWith({ files: parts[2]?.batch });
});

it('TH232 refuses a staged retry after sign-out, replacement or removal of attachments', async () => {
  const draft = transfer([make(3)]);
  const upload = vi.fn().mockResolvedValue(accepted);
  const submit = vi.fn().mockResolvedValue({ ok: false, error: { code: 'INTERNAL', message: 'Missing receipt' } });
  await withNativeFiles(upload, draft, submit);
  draft.active = () => false;
  expect((await withNativeFiles(upload, draft, submit)).ok).toBe(false);
  draft.active = () => true;
  draft.files[0] = make(3);
  expect((await withNativeFiles(upload, draft, submit)).ok).toBe(false);
  draft.files.length = 0;
  expect((await withNativeFiles(upload, draft, submit)).ok).toBe(false);
  expect(upload).toHaveBeenCalledTimes(1);
  expect(submit).toHaveBeenCalledTimes(1);
});
