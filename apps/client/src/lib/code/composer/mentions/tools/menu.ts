import { insertionOf, type Insertion } from '../insertion';
import { mentionEntries } from '../lists/entries';
import type { MentionEntry, MentionSources } from '../sources';
import type { Trigger } from '../trigger';

export type ToolEntry = Extract<MentionEntry, { readonly kind: 'command' | 'skill' }>;
const VISIBLE_PER_GROUP = 24;

function at(kind: 'slash-command' | 'skill', offset: number): Trigger {
  return { kind, query: '', start: offset, end: offset };
}

function available(entry: MentionEntry): entry is ToolEntry {
  if (!entry.available.can || (entry.kind !== 'command' && entry.kind !== 'skill')) return false;
  return entry.kind === 'skill' || entry.command.effect === 'text' || entry.command.name === 'model';
}

export function toolEntries(sources: MentionSources, caret: number): readonly ToolEntry[] {
  const commands = mentionEntries(at('slash-command', caret), sources, [])
    .filter((entry): entry is ToolEntry => entry.kind === 'command' && available(entry));
  const skills = mentionEntries(at('skill', caret), sources, []).filter(available);
  return [...commands.slice(0, VISIBLE_PER_GROUP), ...skills.slice(0, VISIBLE_PER_GROUP)];
}

export function insertTool(choice: ToolEntry, prompt: string, caret: number): Insertion | null {
  const offset = Math.min(prompt.length, Math.max(0, caret));
  const trigger = at(choice.kind === 'skill' ? 'skill' : 'slash-command', offset);
  const insertion = insertionOf(trigger, choice, prompt);
  if (insertion === null || insertion.text === '') return insertion;
  return withLeadingSpace(insertion, prompt);
}

export function insertWorkspaceTrigger(prompt: string, caret: number): Insertion {
  const offset = Math.min(prompt.length, Math.max(0, caret));
  return withLeadingSpace({ start: offset, end: offset, text: '@' }, prompt);
}

function withLeadingSpace(insertion: Insertion, prompt: string): Insertion {
  const previous = prompt[insertion.start - 1];
  if (previous === undefined || /\s/u.test(previous)) return insertion;
  return { ...insertion, text: ` ${insertion.text}` };
}
