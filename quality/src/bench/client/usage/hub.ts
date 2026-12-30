// The use of the agent programs that the hub sums for the dialog Agent usage: generated, the same at each run (pure).
import type { Answers } from "../detail/answers.ts";

type Row = Record<string, unknown>;

export const DEVICES = 10;
export const REPOSITORIES = 150;
/** The most rows that the hub gives for one split, and the sessions that the page asks for. */
const ROW_LIMIT = 1000;
const SESSIONS = 50;
/** Different devices, models and repositories in one day. */
const USES_A_DAY = 60;
const DAY_MS = 86_400_000;
const HOUR_MS = 3_600_000;
export const MODELS = [
  ["CLAUDE_CODE", "claude-opus-5-5"], ["CLAUDE_CODE", "claude-sonnet-5"], ["CLAUDE_CODE", "claude-haiku-5"], ["CODEX", "gpt-5.1-codex"],
  ["CODEX", "gpt-5.1-codex-mini"], ["CODEX", "local-model"], ["GROK", "grok-5"], ["GROK", "grok-5-code"],
] as const;

export interface Use {
  day: string;
  device: number;
  model: number;
  repository: number;
  sessions: number;
}

const dayOf = (moment: number): string => new Date(moment).toISOString().slice(0, 10);

/** The use of `days` days that end on `lastDay`, newest first. */
export function usesOf(lastDay: string, days: number): Use[] {
  const last = Date.parse(`${lastDay}T00:00:00Z`);
  return Array.from({ length: days * USES_A_DAY }, (_, at) => ({
    day: dayOf(last - Math.floor(at / USES_A_DAY) * DAY_MS), device: at % DEVICES, model: (at * 5 + Math.floor(at / 11)) % MODELS.length, repository: (at * 7 + Math.floor(at / 13)) % REPOSITORIES, sessions: 1 + (at % 3),
  }));
}

const deviceOf = (at: number): Row => ({ id: `0190e000-0000-7000-8000-${String(at).padStart(12, "0")}`, name: `studio-${at}`, os: at % 2 === 0 ? "LINUX" : "MACOS", distribution: at % 2 === 0 ? "debian" : null, batteries: [] });
const repositoryOf = (at: number): string => `github.com/acme/project-${String(at).padStart(3, "0")}`;

const sumsOf = (sessions: number): Row => ({
  sessions, prompts: sessions * 14, toolCalls: sessions * 120, inputTokens: sessions * 6100, outputTokens: sessions * 71_000, cacheReadTokens: sessions * 730_000, cacheWriteTokens: sessions * 20_000,
  estimatedCostUsd: sessions * 1.37, unpricedTokens: 0,
});

type Part = "day" | "device" | "model" | "repository";

/** One row for each group, in the order of its first use. */
export function split(uses: readonly Use[], by: readonly Part[]): { first: Use; sessions: number }[] {
  const groups = new Map<string, { first: Use; sessions: number }>();
  for (const use of uses) {
    const key = by.map((part) => use[part]).join("|");
    const group = groups.get(key) ?? { first: use, sessions: 0 };
    group.sessions += use.sessions;
    groups.set(key, group);
  }
  return [...groups.values()].slice(0, ROW_LIMIT);
}

function rowsOf(uses: readonly Use[], by: readonly Part[]): Row[] {
  return split(uses, by).map(({ first, sessions }) => ({
    ...sumsOf(sessions), day: first.day, source: MODELS[first.model]?.[0], model: MODELS[first.model]?.[1], device: deviceOf(first.device), repository: repositoryOf(first.repository),
  }));
}

/** The account of the first program, near its limit, so that the button Limits is there. */
const ACCOUNTS: Row[] = ["CLAUDE_CODE", "CODEX"].map((source, at) => ({
  key: String(at + 1).repeat(64), shortKey: String(at + 1).repeat(8), source, profile: null, plan: "Pro", reportedAt: new Date().toISOString(),
  devices: Array.from({ length: DEVICES }, (_, device) => deviceOf(device)).map(({ id, name }) => ({ id, name })),
  limits: ["five_hour", "seven_day"].map((window, each) => ({ window, usedPercent: 40 + 20 * each, resetsAt: new Date(Date.now() + (each + 1) * 40 * HOUR_MS).toISOString(), reached: false })),
}));

const sessionOf = (use: Use, at: number): Row => ({
  ...sumsOf(1), id: `session-${at}`, device: deviceOf(use.device), source: MODELS[use.model]?.[0], model: MODELS[use.model]?.[1], repository: repositoryOf(use.repository),
  startedAt: new Date(Date.now() - (at + 3) * HOUR_MS).toISOString(), lastUseAt: new Date(Date.now() - (at + 1) * HOUR_MS).toISOString(), recent: false,
});

/** The whole answer of the dialog for the days of its filter. */
function usageOf(lastDay: string, days: number): Row {
  const uses = usesOf(lastDay, days);
  const total = sumsOf(uses.reduce((sum, use) => sum + use.sessions, 0));
  const states = Array.from({ length: DEVICES }, (_, at) => ({ state: "READING", device: deviceOf(at) }));
  return {
    days: { firstDay: uses.at(-1)?.day, lastDay, pricesAsOf: "2026-12-01", rows: rowsOf(uses, ["day", "model"]), total },
    models: { rows: rowsOf(uses, ["model"]) },
    devices: { rows: rowsOf(uses, ["device"]), devices: states },
    repositories: { rowsLeftOut: 0, rows: rowsOf(uses, ["repository"]), total },
    newest: { rows: rowsOf(uses, ["repository", "day"]) },
    shares: { rows: rowsOf(uses, ["device", "model"]) },
    everyone: { accounts: ACCOUNTS, devices: states },
    sessions: { sessionsLeftOut: uses.length - SESSIONS, sessions: uses.slice(0, SESSIONS).map(sessionOf) },
  };
}

/** The answers are made before the page asks: the sums are the work of the hub. */
export function usageAnswers(): Answers {
  const made = new Map([30, 90].map((days) => { const answer = usageOf(dayOf(Date.now()), days); return [String((answer["days"] as Row)["firstDay"]), answer]; }));
  return {
    CodeLimits: () => ({ agentUsage: { accounts: ACCOUNTS } }),
    AgentUsage: ({ filter }) => {
      const answer = made.get((filter as { firstDay: string }).firstDay);
      if (answer === undefined) throw new Error("bench: the dialog asked for days that the harness did not make");
      return answer;
    },
  };
}
