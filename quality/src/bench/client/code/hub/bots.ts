// S61: from the click on a bot in the thread list of Code to its page and its Home with 100 triggers; then to another bot.
import type { Page } from "../../engine.ts";
import { linkSelector } from "../../screens.ts";
import { STALL_MS, until } from "../../watch.ts";
import { clicked, deviceId, deviceName, onDesk, sit, type Desk } from "../desk.ts";
import { measured, type Waits } from "../steps.ts";
import { worldOf } from "../world.ts";

const world = worldOf([]);
const BOTS = 50;
const DEVICES = 20;
/** The most that the page asks for. */
const TRIGGERS = 100;
const STATES = ["ACTIVE", "ACTIVE", "ACTIVE", "PAUSED"] as const;
const INSTRUCTIONS = "Read the new issues of the repository and give each one a label. When an issue names a crate, name its owner. ".repeat(8);

const idOf = (at: number): string => `0190f000-0000-7000-8000-${at.toString(16).padStart(12, "0")}`;
const nameOf = (at: number): string => `triage-${String(at).padStart(2, "0")}`;

function botOf(at: number): Record<string, unknown> {
  const place = { anyDevice: false, deviceId: deviceId(at % DEVICES), folder: `/srv/project-${at}` };
  return {
    id: idOf(at), name: nameOf(at), handle: `@anima-${nameOf(at)}`, program: at % 2 === 0 ? "claude_code" : "codex", localModel: null, projectId: idOf(1000), repositoryId: idOf(1001),
    place, instructions: INSTRUCTIONS, schedule: { time: "09:00", days: ["MONDAY", "WEDNESDAY", "FRIDAY"], everyHours: null, timeZone: "UTC" }, events: ["MENTION", "LABEL"],
    askers: Array.from({ length: 10 }, (_, asker) => ({ account: String(1000 + asker), login: `person-${asker}` })), workers: 2, workerCaution: 16, state: STATES[at % STATES.length], reason: null, reasonUntil: null,
    nextAt: "2027-01-08T09:00:00Z", upcoming: ["2027-01-08T09:00:00Z", "2027-01-11T09:00:00Z"], activeRun: null, activeWorkers: 0, skippedWhilePaused: 0,
    terms: { confirmedAt: "2026-12-01T08:00:00Z", revision: 3, program: "claude_code", place }, hubLoadWarning: false, revision: 3, createdAt: "2026-12-01T08:00:00Z", changedAt: "2026-12-01T08:00:00Z",
  };
}

/** Each bot has its own number of waiting triggers, so the number of closed ones says whose Home is on the screen. */
const waitingOf = (at: number): number => 1 + (at % 10);

const triggersOf = (at: number): Record<string, unknown>[] => Array.from({ length: TRIGGERS }, (_, trigger) => ({
  id: `0190f100-0000-7000-${(0x8000 + at).toString(16)}-${trigger.toString(16).padStart(12, "0")}`, bot: idOf(at), kind: trigger % 3 === 0 ? "SCHEDULE" : "MENTION", reference: `acme/web#${trigger + 1}`, repositoryId: idOf(1001),
  author: "1001", authorLogin: "person-1", at: new Date(Date.UTC(2026, 11, 8, 8) - trigger * 3_600_000).toISOString(), outcome: trigger < waitingOf(at) ? "WAITING" : "STARTED", reason: null, thread: null,
}));

const answers = {
  CodeBots: () => ({
    bots: Array.from({ length: BOTS }, (_, at) => botOf(at)),
    devices: { edges: Array.from({ length: DEVICES }, (_, at) => ({ node: { id: deviceId(at), name: deviceName(at) } })) },
  }),
  CodeBotTriggers: ({ bot }: Record<string, unknown>) => ({ botTriggers: { nodes: triggersOf(Number.parseInt(String(bot).slice(-12), 16)) } }),
};

const ROWS = "[...document.querySelectorAll('aside.inbox li.bot button.main')]";
const open = (page: Page, at: number): Promise<number> => clicked(page, `aside.inbox li.bot button.main:has-text("${nameOf(at)}")`,
  `() => document.querySelector('article.bot[aria-label="${nameOf(at)}"]') !== null && [...document.querySelectorAll('.home .fold')].some((each) => each.textContent.replace(/\\s/g, '') === 'Closed${TRIGGERS - waitingOf(at)}')`, { timeout: STALL_MS });

async function openOnce(desk: Desk): Promise<Waits> {
  const { context, page } = await sit(desk, world, { answers });
  try {
    await page.click(linkSelector("/code"));
    await until(page, `${ROWS}.length === ${BOTS}`, STALL_MS);
    await page.waitForLoadState("networkidle");
    return { bot_open: await open(page, 4), bot_other: [await open(page, 5), await open(page, 6)] };
  } finally {
    await context.close();
  }
}

export const s61CodeBots = onDesk((desk) => measured(desk, "s61", openOnce, {
  notes: [
    `${BOTS} bots in the list; ${TRIGGERS} triggers of each bot`,
    "each request passes through the harness, which answers at once: the hub is not inside",
  ],
}), openOnce);
