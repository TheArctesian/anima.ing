import { expect, it } from 'vitest';
import { FIRST_CHOICE, type DraftChoice } from '../../draft/choice';
import { startCatalogue, startEngine } from './engine';

it('THR-293: the composer of a session that the hub places offers Claude Code and Codex, each with its default model only', () => {
  const { catalogue, choice } = startCatalogue(FIRST_CHOICE);
  expect(catalogue.providers.map((provider) => provider.id)).toEqual(['claude_code', 'codex']);
  expect(catalogue.models.map((model) => [model.provider, model.id])).toEqual([['claude_code', 'default'], ['codex', 'default']]);
  expect(catalogue.notice?.words).toBe('A session on another machine starts with the default model of its program.');
  expect(choice.provider).toBe('claude_code');
});

it('THR-293: a send starts the session with the prompt, a file is refused, and a choice of program goes to the page', async () => {
  const sent: string[] = [];
  let picked: DraftChoice | null = null;
  const engine = startEngine(FIRST_CHOICE, (next) => (picked = next), (prompt) => {
    sent.push(prompt);
    return Promise.resolve({ ok: true });
  });
  expect(await engine.send({ prompt: 'Fix the build', attachments: [] })).toEqual({ ok: true });
  const file = { id: 'a', kind: 'file', name: 'x.txt' } as unknown as Parameters<typeof engine.send>[0]['attachments'][number];
  expect(await engine.send({ prompt: 'With a file', attachments: [file] })).toEqual({ ok: false, words: 'Files can be attached after the session has started.' });
  expect(sent).toEqual(['Fix the build']);
  await engine.choose({ ...engine.choice, provider: 'codex' });
  expect(picked).toMatchObject({ program: 'codex' });
});
