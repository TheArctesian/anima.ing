/** The words of the card of a bot draft (THR-295): what the draft gives, and what the form still asks for. */
import type { AgentThreadLaunchProgram } from '../api';
import { EVENT_CHIPS, scheduleWords } from '../words';
import type { BotSeed, DraftGap } from './draft';

export interface CardWords {
  readonly title: string;
  /** The first line of what each run does; `null` when the draft does not say. */
  readonly does: string | null;
  /** The program and when the bot runs, as far as the draft says. */
  readonly facts: string;
  /** "Still to choose: …"; `null` when the draft gives each field. */
  readonly missing: string | null;
}

const GAP_WORDS: Readonly<Record<DraftGap, string>> = {
  name: 'a name', instructions: 'what it does', repository: 'the repository', trigger: 'when it runs',
};

function listed(parts: readonly string[]): string {
  if (parts.length < 2) return parts.join('');
  return `${parts.slice(0, -1).join(', ')} and ${parts.at(-1) ?? ''}`;
}

export function cardWords(seed: BotSeed, programName: (program: AgentThreadLaunchProgram) => string): CardWords {
  const name = seed.name?.trim() ?? '';
  const does = seed.instructions?.trim().split('\n')[0]?.trim() ?? '';
  const runs = [...(seed.schedule === undefined ? [] : [scheduleWords(seed.schedule)]), ...(seed.events ?? []).map((kind) => EVENT_CHIPS[kind])];
  const facts = [...(seed.program === undefined ? [] : [programName(seed.program)]), ...(runs.length === 0 ? [] : [`Runs: ${runs.join(', ')}`])];
  return {
    title: name === '' ? 'New bot' : name,
    does: does === '' ? null : does,
    facts: facts.join(' · '),
    missing: seed.missing.length === 0 ? null : `Still to choose: ${listed(seed.missing.map((gap) => GAP_WORDS[gap]))}.`,
  };
}
