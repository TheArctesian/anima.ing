// The threads that the page Code reads from the desktop shell: generated, the same at each run (pure).

export type Row = Record<string, unknown>;

/** What the stand-in of the desktop shell takes (`Scenario` in `apps/client/browser/gallery/threads/desktop-shell.ts`). */
export interface World {
  rows: Row[];
  threads: Record<string, Row>;
  running: Row[];
  listings: Row[];
  updates: Row[];
  files: { path: string; folder: boolean }[];
}

/** The threads that the runner lists, and how many of their session files the page asks for (`limit` in `desktop/agent-threads/shell.ts`). */
const THREADS = 500;
const FILE_ROWS = 200;
/** One thread in three hours: 56 of a week in the list, the older ones in Settled. */
const MINUTES_APART = 180;
const PROJECTS = 12;
const TOOLS = 10;
const TOOL_OUTPUT = "crates/hub/src/devices/store.rs:118: SELECT id, name, site_id FROM devices.devices WHERE id = $1\n".repeat(12);

const idOf = (n: number): string => `0190c000-0000-7000-8000-${n.toString(16).padStart(12, "0")}`;

/** `turns` of 16 entries each. */
export interface Talk {
  id: string;
  title: string;
  turns: number;
}

/** The most entries that the page keeps of a thread (`ENTRY_LIMIT`): 125 turns of 16. */
export const LONG: Talk = { id: idOf(1001), title: "Move the gateway to one session table", turns: 125 };
export const TYPICAL: Talk = { id: idOf(1002), title: "Explain the merge train", turns: 6 };

/** Threads as long as the page keeps them, each with the same entries. */
export const longTalks = (count: number): Talk[] => Array.from({ length: count }, (_, at) => ({ id: idOf(3001 + at), title: `Move part ${at + 1} to one table`, turns: LONG.turns }));

/** Ten threads whose programs work at the same time. */
export const WORKERS: Talk[] = Array.from({ length: 10 }, (_, at) => ({ id: idOf(2001 + at), title: `Run the checks of part ${at + 1}`, turns: 1 }));

/** The last words of the last answer of a thread: the page shows them once the thread is on the screen. */
export const lastWords = (talk: Talk): string => `End of turn ${talk.turns} of ${talk.title}.`;

const answer = (talk: Talk, turn: number): string => [
  `The change of step ${turn} is on the branch. The gate **limits** passes, and \`quality/baseline.json\` is the same.`,
  "## What changed",
  "- `store.rs` reads the rows of one device in one statement.\n- `graphql.rs` gives them to the page in the order of the names.\n- The test `api_005` counts the statements.",
  "```rust\npub async fn rows(pool: &PgPool, device: DeviceId) -> Result<Vec<Row>, StoreError> {\n    sqlx::query_as(ROWS).bind(device).fetch_all(pool).await.map_err(StoreError::from)\n}\n```",
  `Run the gates of the changed paths before the merge. End of turn ${turn} of ${talk.title}.`,
].join("\n\n");

/** The updates of a thread as the runner sends them again to each new watch. */
function updatesOf(talk: Talk): Row[] {
  const updates: Row[] = [];
  const push = (change: Row): void => void updates.push({ thread: talk.id, seq: updates.length + 1, ...change });
  const say = (text: string): void => { push({ change: "said", event: { kind: "message", text, parent: null } }); };
  for (let turn = 1; turn <= talk.turns; turn++) {
    push({ change: "prompt", text: `Step ${turn}: read the rows of a device in one statement, then run the tests of the store.`, source: "person" });
    for (let tool = 0; tool < TOOLS; tool++) {
      if (tool % 4 === 0) say(`I will look at part ${tool + 1} of the store first, because the test counts its statements.`);
      const id = `call-${turn}-${tool}`;
      push({ change: "said", event: { kind: "tool_call", id, name: tool % 2 === 0 ? "Bash" : "Read", input: `{"command":"rg -n 'SELECT id' crates/hub/src --max-count ${tool}"}` } });
      push({ change: "said", event: { kind: "tool_output", id, output: TOOL_OUTPUT, failed: false } });
    }
    say(answer(talk, turn));
    push({ change: "said", event: { kind: "turn_ended", outcome: "completed", detail: null } });
  }
  return updates;
}

/** The sequence number after the last update of a thread. */
export const nextSeq = (talk: Talk): number => updatesOf(talk).length + 1;

export const runningRow = (talk: Talk, state: "idle" | "working"): Row => ({
  id: talk.id, program: "claude_code", title: talk.title, folder: "/Users/you/project-1", mode: "full_access", model: "claude-opus-5-5",
  session: null, ended: null, open: [], state, started: "2026-12-01T08:00:00.000Z",
});

/** 80 paths, the most that the `@` list asks for. Each letter of "comp" leaves fewer, so the length of the list says which answer it shows. */
export const MENTION_STEPS = [
  { key: "@", rows: 80 }, { key: "c", rows: 75 }, { key: "o", rows: 70 }, { key: "m", rows: 60 }, { key: "p", rows: 50 },
] as const;

function filesOf(): World["files"] {
  const nameOf = (at: number): string => (at < 50 ? "compose" : at < 60 ? "common" : at < 70 ? "code" : at < 75 ? "chat" : "table");
  return Array.from({ length: 80 }, (_, at) => ({ path: `apps/web/devi/${nameOf(at)}-view-${at}.ts`, folder: false }));
}

const fileRow = (at: number): Row => ({
  id: idOf(at), program: at % 3 === 0 ? "codex" : "claude_code", title: `Review step ${at} of the device page and its tests`, folder: `/Users/you/project-${at % PROJECTS}`,
  branch: at % 4 === 0 ? `fix/device-page-${at}` : "main", model: at % 3 === 0 ? "gpt-5.1-codex" : "claude-opus-5-5", tail: "turn_ended",
  started: `@-${(at + 1) * MINUTES_APART + 60}`, last: `@-${(at + 1) * MINUTES_APART}`,
});

/** The chats of the page whose title holds the words. */
export const chatsNamed = (words: string): number => Array.from({ length: FILE_ROWS }, (_, at) => String(fileRow(at)["title"])).filter((title) => title.includes(words)).length;

/** The list of 500 threads, and the threads of the runner with what they said. */
export function worldOf(talks: Talk[]): World {
  return {
    rows: Array.from({ length: FILE_ROWS }, (_, at) => fileRow(at)),
    threads: {},
    running: talks.map((talk) => runningRow(talk, "idle")),
    listings: Array.from({ length: THREADS }, (_, at) => ({ thread: idOf(at), started_by_anima: true, pinned: false, archived: false, title: null, removed: false })),
    updates: talks.flatMap(updatesOf),
    files: filesOf(),
  };
}
