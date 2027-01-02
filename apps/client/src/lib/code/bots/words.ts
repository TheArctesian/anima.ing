/**
 * The words of the screens of bots (THR-265 to THR-284): fixed words for each state, reason, kind and outcome of the
 * hub. Pure, with the clock and the time zone as parameters, so a test reads the same words on each computer. No text
 * of GitHub or of a run comes in here except a login, which the caller shows as data (MCP-008).
 */
import type { Bot } from './api';
import type { BotEventKind, BotPauseCause, BotReason, BotRunReason, BotState, BotTriggerKind, BotTriggerOutcome, BotWeekday } from '$lib/hub/generated/graphql';

export const STATE_WORDS: Readonly<Record<BotState, string>> = {
  ACTIVE: 'Active',
  PAUSED: 'Paused',
  WAITING: 'Waits',
  BROKEN: 'Broken',
};

export const KIND_WORDS: Readonly<Record<BotTriggerKind, string>> = {
  SCHEDULE: 'Schedule',
  MENTION: 'Mention',
  LABEL: 'Label',
  FAILED_WORKFLOW_RUN: 'Failed run',
  ISSUE_OPENED: 'Issue opened',
  PULL_REQUEST_OPENED: 'PR opened',
  MANUAL: 'Run by hand',
  WORKSTREAM: 'A workstream changed',
};

export const OUTCOME_WORDS: Readonly<Record<BotTriggerOutcome, string>> = {
  STARTED: 'Started',
  WAITING: 'Waits',
  SKIPPED: 'Skipped',
  REFUSED: 'Refused',
  MISSED: 'Missed',
};

const DAY_WORDS: Readonly<Record<BotWeekday, string>> = {
  MONDAY: 'Mon', TUESDAY: 'Tue', WEDNESDAY: 'Wed', THURSDAY: 'Thu', FRIDAY: 'Fri', SATURDAY: 'Sat', SUNDAY: 'Sun',
};

export const WEEKDAYS: readonly BotWeekday[] = ['MONDAY', 'TUESDAY', 'WEDNESDAY', 'THURSDAY', 'FRIDAY', 'SATURDAY', 'SUNDAY'];

/** Where a run goes, in words: "any device", "the hub", or the name of the node. */
export function placeName(bot: Pick<Bot, 'place'>, nodes: ReadonlyMap<string, string>): string {
  if (bot.place.anyDevice) return 'any device';
  const device = bot.place.deviceId;
  return device === null ? 'the hub' : (nodes.get(device) ?? 'its node');
}

/** HH:MM on the clock of `zone`. */
export function clock(at: Date, zone: string): string {
  return new Intl.DateTimeFormat('en-GB', { hour: '2-digit', minute: '2-digit', hour12: false, timeZone: zone }).format(at);
}

function dayKey(at: Date, zone: string): string {
  return new Intl.DateTimeFormat('en-CA', { year: 'numeric', month: '2-digit', day: '2-digit', timeZone: zone }).format(at);
}

/** "09:00" for a time of today, "Tue 09:00" for a time of another day. */
export function dayClock(at: Date, now: Date, zone: string): string {
  if (dayKey(at, zone) === dayKey(now, zone)) return clock(at, zone);
  const day = new Intl.DateTimeFormat('en-GB', { weekday: 'short', timeZone: zone }).format(at);
  return `${day} ${clock(at, zone)}`;
}

/** Where the words of a reason come from: the place of the bot, and the end of a limit. */
/** A bot whose account was removed. The hub never takes a different one by itself (THR-342). */
export const LOST_COPY = 'The account of this bot was removed. It starts nothing until you choose a different one.';
export const LOST_TITLE = 'Its account was removed';

interface ReasonFacts {
  readonly place: string;
  readonly until: Date | null;
  readonly zone: string;
}

const REASONS: Readonly<Record<BotReason, (facts: ReasonFacts) => string>> = {
  NO_MACHINE: () => 'Waiting: no machine can take the run',
  TERMS_NOT_CONFIRMED: () => 'Waits for your confirmation',
  NODE_DOWN: ({ place }) => `Waits for ${place}`,
  LIMITED: ({ until, zone }) => (until === null ? 'Waits for the limit' : `Waits for the limit: resets at ${clock(until, zone)}`),
  CAP: () => 'Waits: a limit of threads is full',
  ACTIVE_RUN: () => 'Skipped: the last run is still working',
  PAUSED: () => 'Skipped: the bot is paused',
  NOT_ON_LIST: () => 'Not on the list',
  FORK: () => 'Refused: the run is on a branch of a fork',
  PENDING_FULL: () => 'Refused: too many triggers wait',
  WAITED_TOO_LONG: () => 'Refused: it waited 24 hours',
  PROGRAM_MISSING: ({ place }) => `The program is not installed on ${place}`,
  NOT_SIGNED_IN: ({ place }) => `The program is not signed in on ${place}`,
  NODE_TERMS_NOT_CONFIRMED: ({ place }) => `The terms of the program are not confirmed on ${place}`,
  WORK_OFF: ({ place }) => `"Takes work" is off on ${place}`,
  THREADS_OFF: ({ place }) => `"Threads may start here" is off on ${place}, or the folder is not in its list`,
  HUB_SIGN_IN_MISSING: () => 'The hub has no copy of the sign-in',
  INSTALL_FAILED: () => 'The hub could not install the program',
  REPOSITORY_GONE: () => 'The repository is gone or not connected',
  RUNNER_NOT_READY: ({ place }) => `Waits for the runner of ${place}`,
  NOTHING_CHANGED: () => 'Skipped: nothing changed in its workstream',
  LEAD_NEEDS_COMPUTER: () => 'Refused: a bot that leads a workstream must run on a computer, not on the hub',
  COMPUTER_OUTDATED: () => 'Waits: the computer needs an update of Anima.ing',
  EDITED: () => 'Refused: the issue or comment changed after the check',
  NOT_HANDLED: () => 'Missed: the hub did not start it on time',
};

/** Why a bot or a trigger waits, was skipped or was refused, or why a bot is broken; the fixed words of each reason. */
export function reasonWords(reason: BotReason, place: string, until: Date | null, zone: string): string {
  // A newer hub can send a reason that this client does not know.
  const words = (REASONS as Partial<typeof REASONS>)[reason];
  return words?.({ place, until, zone }) ?? reason.toLowerCase().replaceAll('_', ' ');
}

const PAUSE_WORDS: Readonly<Record<BotPauseCause, string>> = {
  FAILURES: 'Paused after 5 failures',
  COMPUTER_OFF: 'Paused: its computer was off for 7 days',
};

/** Why the hub paused the bot (THR-297, THR-338); null for a pause of the person, and on a hub that does not say it. */
export function pauseWords(bot: Pick<Bot, 'state' | 'pauseCause'>): string | null {
  return bot.state === 'PAUSED' && bot.pauseCause ? PAUSE_WORDS[bot.pauseCause] : null;
}

const FAILURE_WORDS: Readonly<Partial<Record<BotRunReason, string>>> = {
  STEP_FAILED: 'a step of the run failed',
  ISOLATION_FAILED: 'the isolation of the run failed',
  SECRET_FAILED: 'a secret could not be given to it',
  WORKSPACE_FAILED: 'its workspace could not be made',
  PROGRAM_MISMATCH: 'the program was not the expected one',
  TIMED_OUT: 'it took too long',
  LIMIT_DISK: 'it used too much disk',
  BUFFER_FULL: 'its output was not taken in time',
  SIGN_IN_REMOVED: 'the sign-in was removed',
  SIGN_IN_REFUSED: 'the vendor refused the account',
  TURN_FAILED: 'the last turn failed',
  START_FAILED: 'the program did not start',
  PROGRAM_FAILED: 'the program ended with an error',
  PROGRAM_KILLED: 'something ended the program',
  NOT_FOLLOWED: 'the hub no longer followed it',
  RUNNER_LOST: 'the runner no longer had it',
  ORPHAN: 'the runner lost the hub for too long',
  UPDATE: 'the runner stopped during it',
  LAUNCH_UNKNOWN: 'the hub does not know its start',
  NODE_UNAVAILABLE: 'the machine left the hub',
};

/** Why the last run failed or was lost, in the words of `anima code bot runs`. */
export function failureWords(reason: BotRunReason): string {
  return FAILURE_WORDS[reason] ?? 'a different failure';
}

/** The short words of each event on its toggle of "Runs when" (THR-293); the long words say what it is. */
export const EVENT_CHIPS: Readonly<Record<BotEventKind, string>> = {
  MENTION: '@mentioned',
  LABEL: 'Labelled',
  FAILED_WORKFLOW_RUN: 'CI fails',
  ISSUE_OPENED: 'Issue opened',
  PULL_REQUEST_OPENED: 'PR opened',
};

/** The words of one event of GitHub that starts a run (THR-267, OD-THR129, THR-294). */
export function eventWords(kind: BotEventKind, handle: string): string {
  switch (kind) {
    case 'MENTION': return `A comment that names ${handle}`;
    case 'LABEL': return `The label ${handle.replace(/^@/, '')} on an issue or a pull request`;
    case 'FAILED_WORKFLOW_RUN': return 'A failed workflow run on a branch of the repository';
    case 'ISSUE_OPENED': return 'An issue opened in the repository';
    case 'PULL_REQUEST_OPENED': return 'A pull request opened in the repository, not from a fork';
  }
}

/** The words of a schedule (THR-266): a time on days, or an interval, in its time zone. */
export function scheduleWords(schedule: NonNullable<Bot['schedule']>): string {
  if (schedule.everyHours !== null) {
    return `Every ${schedule.everyHours === 1 ? 'hour' : `${String(schedule.everyHours)} hours`} (${schedule.timeZone})`;
  }
  const days = schedule.days.length === WEEKDAYS.length ? 'Each day' : WEEKDAYS.filter((day) => schedule.days.includes(day)).map((day) => DAY_WORDS[day]).join(', ');
  return `${days} at ${schedule.time ?? '--:--'} (${schedule.timeZone})`;
}

/** Each trigger of the bot in words, for "Starts on": the schedule first, then each event. */
export function startsOn(bot: Pick<Bot, 'schedule' | 'events' | 'handle'>): readonly string[] {
  return [...(bot.schedule === null ? [] : [scheduleWords(bot.schedule)]), ...bot.events.map((kind) => eventWords(kind, bot.handle))];
}

/** The warning of the picker for each program (Section 4.19.5 of agent-threads.md), shown by the form and the confirmation (THR-273). */
export const TERMS_COPY: Readonly<Record<Bot['program'], string>> = {
  claude_code: "Anima.ing starts the Claude Code you installed, signed in with your own account. Claude plans are meant for one person's ordinary use. For heavy or unattended runs, Anthropic recommends an API key.",
  codex: "Anima.ing runs the Codex you installed, with your own sign-in. For scripted or unattended work, OpenAI recommends an API key. Don't start Codex runs from things other people can trigger, such as public issues.",
};

/** The warning of a run on a small hub (THR-290). */
export const HUB_LOAD_COPY = 'A run on the hub uses the processor and the memory of the hub, which also runs the database and the hub program. On this hub, a run can make the hub slow.';

/** The caution at 16 active workers of one run (THR-272), in the words of THR-114. */
export const WORKER_CAUTION_COPY = 'Each worker is a full agent session, with its processor, its memory and the use of the account, not a build job. You are over the recommended guidance and at risk of cyberpsychosis from running this many sessions.';
