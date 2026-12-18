import { expect, it, vi } from 'vitest';
import { models } from '../plain/native';

const list = vi.hoisted(() => vi.fn<() => Promise<unknown>>());
vi.mock('$lib/desktop/model-chat', () => ({ listChatModels: list, cancelChat: vi.fn(), sendChat: vi.fn() }));

const GIB = 2 ** 30;

it('separates reported Ollama memory from CPU-only and GPU-only estimates', async () => {
  list.mockResolvedValue({ data: [{
    id: '@ollama/model', runtime: 'Ollama', loaded: true, bytes: 4 * GIB,
    context: 4096, residentBytes: 5 * GIB, vram: 3 * GIB,
  }] });
  const details = (await models('local')).info?.get('@ollama/model');
  expect(details).toContain('2.0 GiB RAM outside VRAM · 3.0 GiB VRAM in use');
  expect(details).toContain('Estimated 4.8 GiB RAM (CPU) or 5.3 GiB VRAM (full GPU)');
  expect(details).toContain('128 KiB/token plus 256/768 MiB overhead');
});

it('ranges over hub variants at the advertised context', async () => {
  const variants = [6, 4].map((size) => ({ sizeBytes: String(size * GIB) }));
  list.mockResolvedValue({ data: [{ id: 'alias', anima: { contextLength: 32768, variants } }] });
  const details = (await models('local')).info?.get('alias');
  expect(details).toContain('4.0–6.0 GiB weights');
  expect(details).toContain('Estimated 8.3–10.3 GiB RAM (CPU) or 8.8–10.8 GiB VRAM (full GPU)');
  expect(details).toContain('at ' + (32768).toLocaleString() + ' tokens');
});

it('keeps models selectable without inventing missing sizes or negative usage', async () => {
  list.mockResolvedValue({ data: [
    { id: 'a', runtime: 'LM Studio', bytes: null },
    { id: 'b', runtime: 'Ollama', bytes: -1, residentBytes: GIB, vram: 2 * GIB },
    { id: 'c', runtime: 'LM Studio', bytes: GIB },
  ] });
  const { ids, info } = await models('local');
  expect(ids).toEqual(['a', 'b', 'c']);
  expect(info?.get('a')).toContain('RAM/VRAM estimate unavailable');
  expect(info?.get('b')).not.toContain('RAM outside VRAM');
  expect(info?.get('b')).toContain('2.0 GiB VRAM in use');
  expect(info?.get('c')).toContain('Estimated 2.3 GiB RAM');
});

it('recommends local cold loads with room for the KV cache, overhead and 2 GiB reserve', async () => {
  const small = { id: '@ollama/a', runtime: 'Ollama', bytes: 4 * GIB, context: 8192, loaded: false };
  list.mockResolvedValue({ availableRamBytes: 7.25 * GIB, data: [
    small,
    { ...small, id: '@lmstudio/b', runtime: 'LM Studio', context: 16384 },
    { ...small, id: '@ollama/c', bytes: small.bytes + 1 },
    { ...small, id: '@ollama/d', loaded: true },
    { ...small, id: 'hub', anima: { contextLength: 8192 } },
    { ...small, id: '@local/custom' },
  ] });
  const { facts, info } = await models('local');
  expect(facts?.get(small.id)?.fit).toBe('fits');
  expect(info?.get(small.id)).toContain('Likely fits on CPU');
  expect(facts?.get('@lmstudio/b')?.fit).toBe('tight');
  expect(info?.get('@lmstudio/b')).toContain('try a smaller model or shorter context');
  expect(facts?.get('@ollama/c')?.fit).toBe('tight');
  for (const id of ['@ollama/d', 'hub', '@local/custom']) expect(facts?.get(id)?.fit).toBeUndefined();
});

it('does not recommend a model with missing or invalid measurements', async () => {
  const model = { id: '@ollama/a', runtime: 'Ollama', bytes: GIB, context: 8192, loaded: false };
  for (const change of [{ availableRamBytes: -1 }, { availableRamBytes: null }, { context: null }, { bytes: 0 }]) {
    list.mockResolvedValue({ availableRamBytes: 8 * GIB, ...change, data: [{ ...model, ...change }] });
    const { facts, info } = await models('local');
    expect(facts?.get(model.id)?.fit).toBe('unknown');
    expect(info?.get(model.id)).toContain('CPU fit unknown');
  }
});
