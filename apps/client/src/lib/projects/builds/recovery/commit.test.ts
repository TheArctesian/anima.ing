// @vitest-environment jsdom
import { expect, it } from 'vitest';
import { load, options } from '../records';

it('rejects a null Git ID for new source builds but keeps prior receipts readable', () => {
  const input = {
    repository: crypto.randomUUID(), commit: '0'.repeat(40), target: 'LINUX_AARCH64',
    strategy: 'AUTO', memoryMib: 1024,
  };
  expect(options(input)).toBeNull();
  const commit = '0'.repeat(38) + 'Af';
  expect(options({ ...input, commit })?.commit).toBe(commit.toLowerCase());
  const saved = [{ input: { ...input, request: crypto.randomUUID() }, job: crypto.randomUUID() }];
  const key = crypto.randomUUID();
  localStorage.setItem(key, JSON.stringify(saved));
  expect(load(localStorage, key)).toEqual(saved);
  localStorage.removeItem(key);
});
