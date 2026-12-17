import { describe, expect, it } from 'vitest';
import type { RunRow } from '$lib/agent-threads/live/run';
import { catalogueOf, changeOf, modelLabel, type EffortOfRow } from './choice';

const row: RunRow & EffortOfRow = { id: 'r1', program: 'codex', folder: '/work/anima', mode: 'ask', model: 'gpt', state: 'idle', session: null, title: 'Fix the gate', started: new Date(0), ended: null, open: [], effort: 'medium' };
const usable = (of: RunRow & EffortOfRow, changes: boolean): string[] => catalogueOf(of, changes).catalogue.modes.filter((mode) => mode.can.can).map((mode) => mode.id);

describe('the choice of a chat that the runner drives', () => {
  it('shows the model, the mode and the effort of the row', () => {
    const { catalogue, choice } = catalogueOf(row, true);
    expect(choice).toMatchObject({ provider: 'codex', model: 'gpt', mode: 'approval-required', effort: 'medium' });
    expect(catalogue.models).toHaveLength(1);
    expect(catalogueOf({ ...row, model: null, effort: null }, true).choice).toMatchObject({ model: 'default', effort: null });
  });

  it("names the chat's model as the runner does, not by its id", () => {
    const listed = [
      { id: 'opus', label: 'Opus 5.5', efforts: [], defaultEffort: null },
      { id: 'claude-opus-5', label: 'Opus 5', efforts: [], defaultEffort: null },
    ];
    expect(modelLabel('claude-opus-5-5', listed)).toBe('Opus 5.5');
    expect(modelLabel('claude-opus-5', listed)).toBe('Opus 5');
    expect(modelLabel('claude-sonnet-4-6', [])).toBe('Sonnet 4.6');
    expect(modelLabel('claude-haiku-4-5-20251001', [])).toBe('Haiku 4.5');
    expect(modelLabel('gpt', [])).toBe('gpt');
    expect(catalogueOf({ ...row, program: 'claude_code', model: 'claude-opus-5-5' }, false, listed).catalogue.models[0]?.label).toBe('Opus 5.5');
  });

  it('offers each effort to Codex, and to Claude Code only the one it runs with', () => {
    expect(catalogueOf(row, true).catalogue.models[0]?.efforts.map((level) => level.label)).toEqual(['Low', 'Medium', 'High', 'Extra High', 'Max']);
    expect(catalogueOf({ ...row, program: 'claude_code' }, true).catalogue.models[0]?.efforts.map((level) => level.id)).toEqual(['medium']);
    expect(catalogueOf(row, false).catalogue.models[0]?.efforts.map((level) => level.id)).toEqual(['medium']);
    expect(catalogueOf({ ...row, effort: null }, false).catalogue.models[0]?.efforts).toEqual([]);
  });

  it('says why for a mode the runner or the program lacks, where the mode can be changed', () => {
    expect(usable(row, true)).toEqual(['approval-required', 'auto-accept-edits', 'full-access']);
    expect(usable({ ...row, program: 'claude_code' }, true)).toEqual(['approval-required', 'auto-accept-edits', 'full-access', 'plan']);
    expect(catalogueOf(row, true).catalogue.modes.find((mode) => mode.id === 'plan')?.can).toEqual({ can: false, reason: 'Codex has no plan mode.' });
    expect(usable(row, false)).toHaveLength(5);
  });

  it('asks the runner for what the new choice changes, and for nothing when it changes nothing', () => {
    const { choice } = catalogueOf(row, true);
    expect(changeOf(row, choice)).toBeNull();
    expect(changeOf(row, { ...choice, mode: 'full-access' })).toEqual({ mode: 'full_access' });
    expect(changeOf(row, { ...choice, effort: 'high' })).toEqual({ effort: 'high' });
    expect(changeOf(row, { ...choice, mode: 'plan', effort: 'max' })).toEqual({ mode: 'plan', effort: 'max' });
    expect(changeOf(row, { ...choice, model: 'gpt-mini' })).toEqual({ model: 'gpt-mini' });
    // A mode the runner does not have, the word for no model, an effort that is no level: nothing is asked.
    expect(changeOf(row, { ...choice, mode: 'auto', model: 'default', effort: 'none' })).toBeNull();
  });
});

describe('the models of the program of a chat', () => {
  const listed = [
    { id: 'gpt', label: 'GPT', efforts: ['low', 'high', 'odd'], defaultEffort: 'low' },
    { id: 'gpt-mini', label: 'GPT mini', efforts: [] },
  ];

  it('lists them where the chat can be changed, each with the efforts it names', () => {
    const { models } = catalogueOf(row, true, listed).catalogue;
    expect(models.map((model) => model.label)).toEqual(['GPT', 'GPT mini']);
    expect(models.map((model) => model.efforts.map((effort) => effort.id))).toEqual([['low', 'high'], []]);
  });

  it('keeps the model of the chat in the list when the program did not name it', () => {
    expect(catalogueOf({ ...row, model: 'older' }, true, listed).catalogue.models.map((model) => model.id)).toEqual(['older', 'gpt', 'gpt-mini']);
    expect(catalogueOf({ ...row, model: null }, true, listed).catalogue.models[0]).toMatchObject({ id: 'default', label: 'Default model' });
  });

  it('shows only the model of the chat without a list, or where nothing can be changed', () => {
    expect(catalogueOf(row, true, []).catalogue.models.map((model) => model.id)).toEqual(['gpt']);
    expect(catalogueOf(row, false, listed).catalogue.models.map((model) => model.id)).toEqual(['gpt']);
  });
});

it('TC12 offers runner speeds and returns to Standard when the next model has no speed control', () => {
  const listed = [
    { id: 'gpt', label: 'GPT', efforts: [], speeds: [{ id: 'fast', label: 'Fast' }] },
    { id: 'gpt-mini', label: 'GPT mini', efforts: [] },
  ];
  const { catalogue, choice } = catalogueOf(row, true, listed);
  expect(catalogue.models[0]?.speeds.map(({ label }) => label)).toEqual(['Standard', 'Fast']);
  expect(choice.speed).toBe('default');
  expect(changeOf(row, { ...choice, speed: 'fast' })).toEqual({ speed: 'fast' });
  const faster = { ...row, speed: 'fast' };
  expect(catalogueOf(faster, true, listed).choice.speed).toBe('fast');
  expect(changeOf(faster, { ...choice, model: 'gpt-mini', speed: null })).toEqual({ model: 'gpt-mini', speed: 'default' });
  expect(catalogueOf(faster, false, listed).catalogue.models[0]?.speeds).toEqual([]);
});

it.each(['codex', 'claude_code'] as const)('keeps local %s switches separate from permission changes', (program) => {
  const local = { ...row, localModel: true as const, program, model: '@ollama/gemma4:26b' };
  const { choice } = catalogueOf(local, true);
  expect(choice).toMatchObject({ runningLocal: true, provider: 'local', localRunner: program });
  const next = { ...choice, model: '@lmstudio/org/model' };
  expect(changeOf(local, next)).toEqual({ model: next.model });
  expect(changeOf(local, { ...next, mode: 'full-access' })).toEqual({ mode: 'full_access' });
  expect(changeOf(local, { ...choice, model: 'default' })).toEqual({ model: 'default' });
  expect(changeOf(local, choice)).toBeNull();
  const busy = catalogueOf({ ...local, state: 'working' }, true);
  expect(busy.choice.runningLocal).toBe(false);
  expect(busy.catalogue.providers[0]?.notice?.words).toContain('idle');
});
