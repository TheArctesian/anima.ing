import { expect, it } from 'vitest';
import { CAN, cannot } from '../../draft';
import type { MentionSources } from '../sources';
import { insertTool, insertWorkspaceTrigger, toolEntries } from './menu';

const sources: MentionSources = {
  commands: [
    { name: 'model', description: 'Change model', builtIn: true, anywhere: true, effect: 'act', available: CAN },
    { name: 'start', description: 'Starts a fresh action', builtIn: false, anywhere: false, effect: 'text', available: CAN },
    { name: 'clear', description: 'Unsupported local action', builtIn: true, anywhere: true, effect: 'act', available: CAN },
    { name: 'plugin', description: 'Unavailable tool', builtIn: false, anywhere: true, effect: 'text', available: cannot('The provider refused it.') },
  ],
  skills: [{ name: 'review', displayName: 'Review', origin: 'repo' }],
  files: async () => [],
};

it('shows only tools the existing composer can choose at the current insertion point', () => {
  expect(toolEntries(sources, 0).map((entry) => entry.id)).toEqual(['command:model', 'command:start', 'skill:review']);
  expect(toolEntries(sources, 5).map((entry) => entry.id)).toEqual(['command:model', 'skill:review']);
});

it('writes the chosen tool into the draft without running it or changing surrounding words', () => {
  const skill = toolEntries(sources, 4).find((entry) => entry.kind === 'skill');
  if (skill === undefined) throw new Error('The advertised skill is missing.');
  const prompt = 'Look here';
  const inserted = insertTool(skill, prompt, 4);
  if (inserted === null) throw new Error('The available skill could not be inserted.');
  expect(prompt.slice(0, inserted.start) + inserted.text + prompt.slice(inserted.end)).toBe('Look $review here');
});

it('opens the workspace mention after the current word without replacing it', () => {
  expect(insertWorkspaceTrigger('Look here', 4)).toEqual({ start: 4, end: 4, text: ' @' });
  expect(insertWorkspaceTrigger('', 0)).toEqual({ start: 0, end: 0, text: '@' });
});
