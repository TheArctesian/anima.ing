import type { Listing } from '../listing/listing';
import { shelfOf } from '../listing/shelf';
import { folderName } from '../thread';
import type { RequestKind, Update } from './run';
import type { LiveThread } from './timeline';
import { allowsCodeNotice, storedNotices, type CodeNoticeEvent } from './notices/preferences';

export const ASK_WORDS: Readonly<Record<RequestKind, string>> = {
  command: 'Asks to run a command',
  file_change: 'Asks to change a file',
  tool: 'Asks to use a tool',
  question: 'Asks a question',
};

export interface Notice {
  readonly thread: string;
  readonly title: string;
  readonly words: string;
}

export interface Looking {
  readonly front: boolean;
  readonly chosen: string | null;
}

export const MERGE_MS = 2_000;
const DONE_MS = 1_500;
const MAX_ASKS = 32;

type Trigger =
  | { readonly kind: 'ask'; readonly request: string; readonly at: Date }
  | { readonly kind: 'failed' | 'done'; readonly at: Date };

interface Pending {
  readonly asks: Trigger[];
  turn?: Trigger;
  timer: ReturnType<typeof setTimeout>;
}

function caused(before: LiveThread | undefined, after: LiveThread, update: Update, at: Date): Trigger | null {
  const change = update.change;
  if (change.change === 'asked' && !before?.asks.some(({ request }) => request === change.request)) {
    return { kind: 'ask', request: change.request, at };
  }
  if (change.change !== 'state' || change.state !== 'idle' || before?.row.state !== 'working' ||
      after.row.lastTurn === 'interrupted') return null;
  return { kind: after.row.lastTurn === 'failed' ? 'failed' : 'done', at };
}

function message(trigger: Trigger, thread: LiveThread): { words: string; event: CodeNoticeEvent } | undefined {
  if (trigger.kind === 'ask') {
    const request = thread.asks.find(({ request }) => request === trigger.request);
    if (request === undefined) return undefined;
    return { words: ASK_WORDS[request.ask.kind], event: request.ask.kind === 'question' ? 'question' : 'approval' };
  }
  if (thread.row.state !== 'idle' || thread.asks.length > 0) return undefined;
  if (trigger.kind === 'failed') return thread.row.lastTurn === 'failed' ? { words: 'Turn failed', event: 'failed' } : undefined;
  return thread.row.lastTurn === 'failed' ? undefined : { words: 'Your turn', event: 'finished' };
}

function suppressed(listing: Listing | undefined, thread: LiveThread, trigger: Trigger, now: Date): boolean {
  if (listing === undefined) return false;
  if (listing.archived || listing.removed) return true;
  return shelfOf(listing, {
    last: thread.last,
    prompted: thread.entries.findLast(({ kind }) => kind === 'prompt')?.at ?? thread.row.started,
    working: thread.row.state === 'working',
    asked: trigger.kind === 'ask' ? trigger.at : null,
  }, now).shelf !== 'active';
}

export class ThreadNotices {
  private readonly waiting = new Map<string, Pending>();

  constructor(private readonly source: {
    readonly now: () => Date;
    readonly looking: () => Looking;
    readonly thread: (id: string) => LiveThread | undefined;
    readonly listing: (id: string) => Listing | undefined;
    readonly deliver: (notice: Notice) => void;
  }) {}

  schedule(before: LiveThread | undefined, after: LiveThread, update: Update, now: Date): void {
    const id = after.row.id;
    const looking = this.source.looking();
    if (looking.front && looking.chosen === id) {
      this.saw(id);
      return;
    }
    const cause = caused(before, after, update, now);
    if (cause === null) return;
    const batch: Pending = this.waiting.get(id) ?? { asks: [], timer: setTimeout(() => this.send(id), MERGE_MS) };
    if (cause.kind === 'ask') {
      if (batch.asks.length < MAX_ASKS) batch.asks.push(cause);
    } else {
      batch.turn = cause;
    }
    this.waiting.set(id, batch);
  }

  clear(): void {
    for (const id of this.waiting.keys()) this.saw(id);
  }

  saw(id: string): void {
    const pending = this.waiting.get(id);
    if (pending === undefined) return;
    clearTimeout(pending.timer);
    this.waiting.delete(id);
  }

  private send(id: string): void {
    const pending = this.waiting.get(id);
    const thread = this.source.thread(id);
    const view = this.source.looking();
    if (pending === undefined) return;
    this.saw(id);
    if (thread === undefined || (view.front && view.chosen === id)) return;
    const now = this.source.now();
    const listing = this.source.listing(id);
    const prefs = storedNotices();
    const possible = pending.turn === undefined ? pending.asks : [...pending.asks, pending.turn];
    for (const trigger of possible) {
      const notice = message(trigger, thread);
      if (notice === undefined || !allowsCodeNotice(prefs, notice.event, now) || suppressed(listing, thread, trigger, now)) continue;
      const still = trigger.at.getTime() + DONE_MS - now.getTime();
      if (trigger.kind === 'done' && still > 0) {
        this.waiting.set(id, { asks: [], turn: trigger, timer: setTimeout(() => this.send(id), still) });
        return;
      }
      const title = listing?.title || thread.row.title || folderName(thread.row.folder);
      this.source.deliver({ thread: id, title, words: notice.words });
      return;
    }
  }
}
