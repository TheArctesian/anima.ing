import { expect, it } from 'vitest';
import { modelIds } from './discovery';

it('only suggests validated model IDs from the requested managed session', () => {
  const intent = { request: 'request', device: 'desk', workspace: 'project', generation: 3, kind: 'models' };
  const models = ['@ollama/demo:7b', 'sample', 'sample', 'https://other', '@local/demo', ''].map((value) => ({ value }));
  const receipt = { ...intent, state: 'completed', result: { outcome: 'models', models: [{ program: 'codex', models }] } };
  expect(modelIds(receipt, intent, 'codex')).toEqual(['@ollama/demo:7b', 'sample']);
  expect(modelIds(receipt, intent, 'claude_code')).toEqual([]);
  for (const key of ['request', 'device', 'workspace', 'generation', 'state']) {
    expect(modelIds({ ...receipt, [key]: null }, intent, 'codex')).toEqual([]);
  }
});
