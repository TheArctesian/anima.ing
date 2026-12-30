/**
 * The row of a bot in the section Bots of the inbox (THR-278, THR-284): the end shows the count of the active workers
 * while a run works, or the next time; the second line says what the bot does now, or what it does next. Pure: the
 * time, the zone and the names of the nodes are parameters.
 */
import type { Bot } from './api';
import { dayClock, pauseWords, placeName, reasonWords, startsOn, STATE_WORDS } from './words';

export interface BotRow {
  readonly id: string;
  readonly name: string;
  /** The end of the first line: `working` with a count, a time, or the state word. */
  readonly end: { readonly kind: 'working'; readonly count: number } | { readonly kind: 'time'; readonly text: string } | { readonly kind: 'state'; readonly text: string };
  readonly line: string;
  /** Broken, waiting or paused by the hub: the row draws its end in the warning colour, as a thread that needs the person. */
  readonly attention: boolean;
  /** Nothing works now: the row is quieter, as an idle thread (mockup code-bots, the bot Releases). */
  readonly quiet: boolean;
}

export interface RowFacts {
  readonly now: Date;
  readonly zone: string;
  readonly nodes: ReadonlyMap<string, string>;
}

function lineOf(bot: Bot, facts: RowFacts): string {
  const place = placeName(bot, facts.nodes);
  if (bot.activeRun !== null) return bot.activeWorkers === 0 ? `A run works on ${place}` : `A run with ${String(bot.activeWorkers)} ${bot.activeWorkers === 1 ? 'worker' : 'workers'}`;
  if (bot.reason !== null) return reasonWords(bot.reason, place, bot.reasonUntil === null ? null : new Date(bot.reasonUntil), facts.zone);
  const paused = pauseWords(bot);
  if (paused !== null) return paused;
  // The end of the row already says Paused: the line says what the bot would start on.
  if (bot.state === 'PAUSED') return bot.skippedWhilePaused === 0 ? (startsOn(bot)[0] ?? 'No trigger') : `${String(bot.skippedWhilePaused)} skipped while paused`;
  if (bot.nextAt !== null) return `Next run ${dayClock(new Date(bot.nextAt), facts.now, facts.zone)} on ${place}`;
  return startsOn(bot)[0] ?? 'No trigger';
}

function endOf(bot: Bot, facts: RowFacts): BotRow['end'] {
  if (bot.activeRun !== null) return { kind: 'working', count: bot.activeWorkers };
  if (bot.state !== 'ACTIVE') return { kind: 'state', text: STATE_WORDS[bot.state] };
  if (bot.nextAt !== null) return { kind: 'time', text: dayClock(new Date(bot.nextAt), facts.now, facts.zone) };
  return { kind: 'state', text: STATE_WORDS.ACTIVE };
}

/** Whether the bot can start nothing until the person does something. */
function asks(bot: Bot): boolean {
  return bot.activeRun === null && (bot.state === 'BROKEN' || bot.state === 'WAITING' || pauseWords(bot) !== null);
}

export function botRow(bot: Bot, facts: RowFacts): BotRow {
  return {
    id: bot.id,
    name: bot.name,
    end: endOf(bot, facts),
    line: lineOf(bot, facts),
    attention: asks(bot),
    quiet: bot.activeRun === null && !asks(bot),
  };
}

/** The bots in the order of the section: a working bot first, then what needs the person, then by name. */
export function botOrder(bots: readonly Bot[]): readonly Bot[] {
  const rank = (bot: Bot): number => (bot.activeRun !== null ? 0 : asks(bot) ? 1 : 2);
  return [...bots].sort((a, b) => rank(a) - rank(b) || a.name.localeCompare(b.name));
}
