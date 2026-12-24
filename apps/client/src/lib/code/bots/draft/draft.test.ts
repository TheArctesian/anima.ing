import { describe, expect, it, vi } from 'vitest';
import type { ToolCall } from '$lib/agent-threads/thread';
import { programName } from '$lib/agent-threads/thread';
import type { BotsApi } from '../api';
import { BotsState } from '../bots.svelte';
import { emptyDraft, inputOf } from '../form/form';
import { cardWords } from './card';
import { draftOf, lastDraft, seeded } from './draft';

function call(output: unknown, change: Partial<ToolCall> = {}): ToolCall {
  return {
    name: 'mcp__anima__anima_bot_draft', kind: 'other', summary: '', input: '{}', patch: null,
    output: typeof output === 'string' ? output : JSON.stringify(output), failed: false, ...change,
  };
}

const WHOLE = {
  draft: {
    name: 'nightly-tests', program: 'codex', projectId: 'p1', repositoryId: 'r1', instructions: 'Fix the failing tests.\nOpen a pull request.',
    anyDevice: true, schedule: { time: '03:00', days: ['MONDAY', 'FRIDAY'], timeZone: 'Europe/Berlin' }, events: [], workers: 1,
  },
  missing: [],
};

describe('THR-295: the draft of a bot from the result of anima_bot_draft', () => {
  it('reads the call of Claude Code and of Codex, and no other call', () => {
    expect(draftOf(call(WHOLE))?.name).toBe('nightly-tests');
    expect(draftOf(call(WHOLE, { name: 'mcp', input: 'anima anima_bot_draft' }))?.name).toBe('nightly-tests');
    expect(draftOf(call(WHOLE, { name: 'mcp', input: 'anima anima_bot_make' }))).toBeNull();
    expect(draftOf(call(WHOLE, { name: 'mcp__anima__anima_bot_make' }))).toBeNull();
    expect(draftOf(call(WHOLE, { failed: true }))).toBeNull();
    expect(draftOf(call(WHOLE, { output: null }))).toBeNull();
    expect(draftOf(call(JSON.stringify(WHOLE).slice(0, 40)))).toBeNull();
    expect(draftOf(call({ draft: WHOLE.draft }))).toBeNull();
  });

  it('leaves out each field that does not fit, and a repository without its project', () => {
    const seed = draftOf(call({
      draft: { name: 7, program: 'grok', repositoryId: 'r1', events: ['MENTION', 'PUSH'], schedule: { time: '09:00', everyHours: 6, timeZone: 'UTC' }, workers: 1.5 },
      missing: ['name', 'repository'],
    }));
    expect(seed).toEqual({ missing: ['name', 'repository'] });
  });

  it('takes the newest draft of a turn', () => {
    const older = call({ draft: { name: 'first' }, missing: [] });
    const newer = call({ draft: { name: 'second' }, missing: [] });
    expect(lastDraft([older, call(null, { name: 'mcp__anima__anima_bot_list' }), newer])?.name).toBe('second');
    expect(lastDraft([call('not json')])).toBeNull();
  });

  it('puts the draft into the form New bot and keeps the form for the rest', () => {
    const seed = draftOf(call(WHOLE));
    if (seed === null) throw new Error('no draft');
    const draft = seeded(emptyDraft('UTC'), seed, 'UTC');
    expect(draft).toMatchObject({
      name: 'nightly-tests', program: 'codex', projectId: 'p1', repositoryId: 'r1', place: 'any', folder: '',
      mode: 'time', time: '03:00', days: ['MONDAY', 'FRIDAY'], timeZone: 'Europe/Berlin', events: [], workers: 1,
    });
    expect(inputOf(draft).ok).toBe(true);
    const partial = seeded(emptyDraft('UTC'), { name: 'triage', missing: ['instructions', 'repository', 'trigger'] }, 'UTC');
    expect(partial).toEqual({ ...emptyDraft('UTC'), name: 'triage' });
  });

  it('says what the draft gives and what the form still asks for', () => {
    expect(cardWords({ missing: ['name', 'repository', 'trigger'] }, programName)).toEqual({
      title: 'New bot', does: null, facts: '', missing: 'Still to choose: a name, the repository and when it runs.',
    });
    const seed = draftOf(call(WHOLE));
    if (seed === null) throw new Error('no draft');
    const words = cardWords(seed, programName);
    expect(words.does).toBe('Fix the failing tests.');
    expect(words.facts).toMatch(/^Codex · Runs: /);
    expect(words.missing).toBeNull();
  });

  it('opens the form New bot with the draft one time, and makes nothing', () => {
    const make = vi.fn();
    const list = vi.fn(() => Promise.resolve({ ok: true as const, value: { bots: [], nodes: new Map<string, string>() } }));
    const bots = new BotsState({ make, bots: list } as unknown as BotsApi, () => new Date(0), 'UTC');
    const seed = { name: 'triage', missing: [] } as const;
    bots.review(seed);
    expect(bots.editing).toBe('new');
    expect(bots.takeSeed()).toBe(seed);
    expect(bots.takeSeed()).toBeNull();
    expect(make).not.toHaveBeenCalled();
  });
});
