import { expect, it, vi } from 'vitest';
import { CAN, cannot } from '../../draft';
import type { Model } from '../catalogue';
import type { ModelFacts } from '../../../mode/facts';
import { suggestLocal } from './suggest';

const draft = { prompt: 'Fix a typo', context: [], attachments: [] };
const check = vi.fn(() => Promise.resolve(true));
function row(id: string, facts: Partial<ModelFacts>): Model {
  return {
    id, label: id, provider: 'local', can: CAN, favourite: false, efforts: [], speeds: [], toggles: [],
    local: { chat: vi.fn(), check, facts: { context: 4096, capabilities: ['tools'], ...facts } },
  };
}
const small = row('@ollama/small', { bytes: 100, loaded: true });
const large = row('@lmstudio/large', { bytes: 200, fit: 'fits', capabilities: ['tool_use', 'vision'] });

it('uses the prompt, excerpt size and file requirements locally without probing either runner', () => {
  const models = [large, small];
  expect(suggestLocal(draft, models)?.model).toBe(small);
  expect(suggestLocal({ ...draft, prompt: 'Debug a race condition' }, models)?.model).toBe(large);
  const context = [{ id: 1, source: { kind: 'reply' as const, sourceThread: 'a', replyId: 'r', text: 'x'.repeat(2000) } }];
  expect(suggestLocal({ ...draft, context }, models)?.model).toBe(large);
  expect(suggestLocal({ ...draft, attachments: [{ kind: 'image', size: 20 }] }, models)?.model).toBe(large);
  expect(check).not.toHaveBeenCalled();
});

it('prefers loaded or fitting models and never silently falls through to an unsuitable route', () => {
  const unknown = row('@ollama/tiny', { bytes: 50 });
  expect(suggestLocal(draft, [unknown, small])?.model).toBe(small);
  expect(suggestLocal(draft, [unknown, large])?.model).toBe(large);
  expect(suggestLocal(draft, [
    row('@local/custom', {}), row('@ollama/tight', { fit: 'tight' }),
    row('@ollama/short', { context: 512, maxContext: 8192 }), row('@ollama/chat', { capabilities: ['completion'] }),
    { ...small, can: cannot('Offline') }, { ...large, local: { chat: vi.fn() } },
  ])).toBeUndefined();
  expect(suggestLocal({ ...draft, prompt: ' ' }, [large])).toBeUndefined();
});
