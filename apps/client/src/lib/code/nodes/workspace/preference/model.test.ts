import { expect, it } from 'vitest';
import { validModel, validRemoteModel } from './model';

it('accepts installed IDs only for named workspace runtimes', () => {
  for (const id of ['@ollama/gemma4:26b', '@lmstudio/org/name', 'vendor-model', '']) expect(validModel(id)).toBe(true);
  for (const id of ['@ollama/', '@lmstudio/', '@server/model', '@ollama/ bad', 'http://example.test', '@ollama/' + 'a'.repeat(248)]) {
    expect(validModel(id)).toBe(false);
  }
});

it('permits canonical custom ports only for shared computers', () => {
  const id = '@local/8080/org/model:tag';
  expect(validRemoteModel(id)).toBe(true);
  expect(validModel(id)).toBe(false);
  for (const invalid of ['8080/', '8080/http://host', '08080/id', '1234/id', '11434/id', '1023/id', '65536/id', '8080/' + 'a'.repeat(244)]) {
    expect(validRemoteModel('@local/' + invalid)).toBe(false);
  }
  expect(validRemoteModel('vendor')).toBe(false);
});
