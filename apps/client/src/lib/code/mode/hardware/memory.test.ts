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
