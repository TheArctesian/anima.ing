/**
 * The Home of a bot (THR-277): its state and next time, then Needs you, In progress, Waiting, then Planned and Closed
 * (folded, with their counts), then "Starts on". The accounts that asked and are not on "Who may ask" have a group of
 * their own (THR-268). Pure: the triggers, the clock and the zone come in; the groups come out.
 */
import type { Bot, BotTrigger } from './api';
import { dayClock, failureWords, KIND_WORDS, LOST_TITLE, OUTCOME_WORDS, pauseWords, placeName, reasonWords, startsOn, STATE_WORDS } from './words';

/** Five rows show in a group, then "Show <n> more" (THR-277). */
export const GROUP_ROWS = 5;

export interface HomeLine {
  readonly id: string;
  readonly title: string;
  readonly detail: string;
  /** The run, when a trigger started one. */
  readonly thread: string | null;
}

/** An account that asked and is not on the list: its numeric ID, and its last login as data (MCP-008). */
export interface Stranger {
  readonly account: string;
  readonly login: string | null;
  readonly times: number;
}

export interface Home {
  readonly state: string;
  readonly next: string | null;
  readonly needsYou: readonly HomeLine[];
  readonly inProgress: readonly HomeLine[];
  readonly waiting: readonly HomeLine[];
  readonly notOnList: readonly Stranger[];
  readonly planned: readonly HomeLine[];
  readonly closed: readonly HomeLine[];
  readonly startsOn: readonly string[];
}

export interface HomeFacts {
  readonly now: Date;
  readonly zone: string;
  readonly nodes: ReadonlyMap<string, string>;
  /** The account of the bot was removed from the hub, which the hub says only as a missing sign-in. */
  readonly lost?: boolean;
}

function triggerLine(trigger: BotTrigger, bot: Bot, facts: HomeFacts): HomeLine {
  const place = placeName(bot, facts.nodes);
  const what = trigger.kind === 'SCHEDULE' ? KIND_WORDS.SCHEDULE : `${KIND_WORDS[trigger.kind]} ${trigger.reference}`;
  const when = dayClock(new Date(trigger.at), facts.now, facts.zone);
  const why = trigger.reason === null ? OUTCOME_WORDS[trigger.outcome] : reasonWords(trigger.reason, place, null, facts.zone);
  return { id: trigger.id, title: what, detail: `${when} · ${place} · ${why}`, thread: trigger.thread };
}

/** What only the person can do now: confirm the terms, fix what breaks the bot, or resume it (THR-273, THR-284, THR-297, THR-338). */
function needs(bot: Bot, facts: HomeFacts): HomeLine[] {
  const place = placeName(bot, facts.nodes);
  const lines: HomeLine[] = [];
  if (bot.terms === null) lines.push({ id: 'terms', title: 'Confirm the terms before the first run', detail: `${bot.program === 'codex' ? 'Codex' : 'Claude Code'} on ${place}`, thread: null });
  if (bot.state === 'BROKEN' && bot.reason !== null) lines.push({ id: 'broken', title: facts.lost === true ? LOST_TITLE : reasonWords(bot.reason, place, null, facts.zone), detail: `Broken · ${place}`, thread: null });
  const paused = pauseWords(bot);
  if (paused !== null) lines.push({ id: 'paused', title: paused, detail: `${bot.pauseReason ? `Last reason: ${failureWords(bot.pauseReason)}` : 'Resume it when the computer is back'} · ${place}`, thread: null });
  return lines;
}

function strangers(triggers: readonly BotTrigger[]): Stranger[] {
  const found = new Map<string, Stranger>();
  for (const trigger of triggers) {
    if (trigger.reason !== 'NOT_ON_LIST' || trigger.author === null) continue;
    const seen = found.get(trigger.author);
    found.set(trigger.author, { account: trigger.author, login: seen?.login ?? trigger.authorLogin, times: (seen?.times ?? 0) + 1 });
  }
  return [...found.values()];
}

export function homeOf(bot: Bot, triggers: readonly BotTrigger[], facts: HomeFacts): Home {
  const place = placeName(bot, facts.nodes);
  const line = (trigger: BotTrigger): HomeLine => triggerLine(trigger, bot, facts);
  const running = triggers.filter((trigger) => trigger.outcome === 'STARTED' && trigger.thread !== null && trigger.thread === bot.activeRun);
  const inProgress = running.length > 0 || bot.activeRun === null ? running.map(line)
    : [{ id: bot.activeRun, title: 'The active run', detail: `${place} · ${String(bot.activeWorkers)} workers`, thread: bot.activeRun }];
  const reason = bot.reason === null ? null : facts.lost === true ? LOST_TITLE : reasonWords(bot.reason, place, bot.reasonUntil === null ? null : new Date(bot.reasonUntil), facts.zone);
  return {
    state: reason === null ? STATE_WORDS[bot.state] : `${STATE_WORDS[bot.state]} · ${reason}`,
    next: bot.nextAt === null ? null : `Next run ${dayClock(new Date(bot.nextAt), facts.now, facts.zone)} on ${place}`,
    needsYou: needs(bot, facts),
    inProgress,
    waiting: triggers.filter((trigger) => trigger.outcome === 'WAITING').map(line),
    notOnList: strangers(triggers),
    planned: bot.upcoming.map((at) => ({ id: at, title: dayClock(new Date(at), facts.now, facts.zone), detail: place, thread: null })),
    closed: triggers.filter((trigger) => trigger.outcome !== 'WAITING' && !running.includes(trigger) && trigger.reason !== 'NOT_ON_LIST').map(line),
    startsOn: startsOn(bot),
  };
}
