import type { Page, Route } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';

const NONE = { settledAt: null, unsettledAt: null, snoozedAt: null, snoozedUntil: null, wokeAt: null };
export const LAST = 120;

const ago = (minutes: number): string => new Date(Date.now() - minutes * 60_000).toISOString();

function entry(sequence: number) {
  const content = sequence % 2 === 1
    ? { change: 'prompt', text: `Question ${String(sequence)}` }
    : { change: 'said', event: { kind: 'message', text: `Answer ${String(sequence)}. The change is in the working tree and the checks pass on both sizes.` } };
  return { sequence: String(sequence), content };
}
const range = (from: number, to: number) => Array.from({ length: to - from + 1 }, (_, index) => entry(from + index));

/** The hub keeps the marks that the phone sends, as the real one does. */
export async function serveThreads(page: Page, extraRows = false): Promise<void> {
  const row = (id: string, title: string, state: string, program: string) => ({
    id, deviceId: 'dev-2', onHub: false, program, state, title, activityAt: ago(5), promptedAt: ago(9), repository: 'storefront', question: null, marks: { ...NONE } as Record<string, string | null | undefined>,
  });
  const rows = [row('grok-1', 'Tidy the order summary', 'idle', 'grok'), row('codex-1', 'Run integration tests', 'working', 'codex'), row('claude-1', 'Read the audit', 'idle', 'claude_code')];
  if (extraRows) rows.push(row('question', 'Check the totals', 'needs_you', 'codex'));
  const inbox = extraRows
    ? [...rows, { ...row('legacy', 'Older computer', 'idle', 'codex'), marks: null }]
    : rows;
  const answers: Record<string, (variables: Record<string, unknown>) => unknown> = {
    MobileThreadInbox: () => ({ agentThreads: { nodes: inbox, pageInfo: { hasNextPage: false, endCursor: null } } }),
    MobileThreadSnapshot: ({ id }) => ({ agentThread: { summary: rows.find((each) => each.id === id), entries: range(LAST - 63, LAST), lastSequence: String(LAST) } }),
    MobileThreadSummaryRefresh: ({ id }) => ({ agentThread: { summary: rows.find((each) => each.id === id), lastSequence: String(LAST) } }),
    MobileThreadHistory: ({ beforeSequence }) => ({ agentThreadHistory: range(Math.max(1, Number(beforeSequence) - 30), Number(beforeSequence) - 1) }),
    MobileMarkThread: ({ thread, change }) => {
      const found = rows.find((each) => each.id === thread);
      const { kind, until } = change as { kind: string; until?: string };
      const marks = { SETTLE: { settledAt: ago(0) }, UNSETTLE: { unsettledAt: ago(0) }, SNOOZE: { snoozedAt: ago(0), snoozedUntil: until }, WAKE: { wokeAt: ago(0) } }[kind];
      if (found) found.marks = { ...NONE, ...marks };
      return { markAgentThread: found };
    },
  };
  await page.route(`${HUB_ORIGIN}/graphql`, async (route: Route) => {
    const body = route.request().postDataJSON() as { query: string; variables: Record<string, unknown> };
    const answer = answers[/^\s*(?:query|mutation) (\w+)/u.exec(body.query)?.[1] ?? ''];
    await (answer === undefined ? route.fallback() : route.fulfill({ json: { data: answer(body.variables) } }));
  });
}
