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
