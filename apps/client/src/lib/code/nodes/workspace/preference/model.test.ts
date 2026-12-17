import { expect, it } from 'vitest';
import { validModel } from './model';

it('accepts installed IDs only for named workspace runtimes', () => {
  for (const id of ['@ollama/gemma4:26b', '@lmstudio/org/name', 'vendor-model', '']) expect(validModel(id)).toBe(true);
  for (const id of ['@ollama/', '@lmstudio/', '@server/model', '@ollama/ bad', 'http://example.test', '@ollama/' + 'a'.repeat(248)]) {
    expect(validModel(id)).toBe(false);
  }
});
