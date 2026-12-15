// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { askFrame, madeShell, rowFrame, saidFrame, stateFrame, THREAD } from './frames.fixture';
import { ThreadsStore } from '../../store.svelte';
import { LiveThreads, REPLAY_GAP_MS, REPLAY_MS } from '../live.svelte';
import { MERGE_MS } from '../notify';
import { TEXT_CHARS, waitingWords, withSent } from '../timeline';
import { OVER_LIMIT } from '../refusals';
import { outcomeFrom, runRowFrom, type Outcome } from '../run';

const NOW = new Date('2026-11-20T10:05:00Z');
const AWAY = { front: false, chosen: null };

afterEach(() => vi.useRealTimers());

function noticeClock() {
  vi.useFakeTimers();
  const time = clock();
  return {
    now: time.now,
    pass: (ms: number) => {
      time.pass(ms);
      vi.advanceTimersByTime(ms);
    },
  };
}

function clock(start = 0): { now: () => Date; pass: (ms: number) => void } {
  let at = start;
  return {
    now: () => new Date(at),
    pass: (ms) => {
      at += ms;
    },
  };
}

describe('the threads that the runner drives', () => {
  it('TH14: updates fold into the thread; a repeat of the watch changes nothing', async () => {
    const shell = madeShell();
    const live = new LiveThreads(shell, () => AWAY, clock().now);
    await live.begin();
    shell.emit(stateFrame(1, 'working'));
    shell.emit(saidFrame(2, { kind: 'message', text: 'Done.', parent: null }));
    shell.emit(saidFrame(2, { kind: 'message', text: 'Done.', parent: null }));
    const thread = live.threads.get(THREAD);
    expect(thread?.entries.map((entry) => entry.kind)).toEqual(['reply']);
    expect(thread?.row.state).toBe('working');
  });

  it('THR-055: a thread that changes while the person looks at it is seen; one in the back is not', async () => {
    const shell = madeShell();
    let looking = { front: true, chosen: THREAD as string | null };
    const live = new LiveThreads(shell, () => looking, clock().now);
    const seen: string[] = [];
    live.seenOpen = (id) => seen.push(id);
    await live.begin();
    shell.emit(stateFrame(1, 'idle'));
    expect(seen).toEqual([THREAD]);
    looking = { front: false, chosen: THREAD };
    shell.emit(stateFrame(2, 'working'));
    expect(seen).toEqual([THREAD]);
  });
});

describe('Code notifications', () => {
  it('THR-215: each new request can notify while another is open, with replay and batch suppression', async () => {
    const shell = madeShell();
    const time = noticeClock();
    const live = new LiveThreads(shell, () => AWAY, time.now);
    await live.begin();
    shell.link(true);
    await Promise.resolve();
    shell.emit(stateFrame(1, 'working'));
    shell.emit(askFrame(2, 'q-1'));
    time.pass(REPLAY_MS + 1);
    expect(shell.notices).toEqual([]);
    shell.emit(askFrame(3, 'q-2'));
    shell.emit(askFrame(4, 'q-3'));
    time.pass(MERGE_MS);
    expect(shell.notices).toEqual([['Fix the test', 'Asks to run a command']]);
    shell.emit(askFrame(5, 'q-4'));
    shell.emit(askFrame(6, 'q-4'));
    time.pass(MERGE_MS);
    expect(shell.notices).toEqual([
      ['Fix the test', 'Asks to run a command'],
      ['Fix the test', 'Asks to run a command'],
    ]);
  });

  it('THR-215: completion waits, drops on a queued turn or open thread, and yields to a failure', async () => {
    const shell = madeShell();
    let looking: { front: boolean; chosen: string | null } = AWAY;
    const time = noticeClock();
    const live = new LiveThreads(shell, () => looking, time.now);
    await live.begin();
    shell.emit(stateFrame(1, 'working'));
    shell.emit(stateFrame(2, 'idle'));
    time.pass(1_499);
    expect(shell.notices).toEqual([]);
    shell.emit(stateFrame(3, 'working'));
    time.pass(MERGE_MS);
    expect(shell.notices).toEqual([]);
    shell.emit(stateFrame(4, 'idle'));
    looking = { front: true, chosen: THREAD };
    live.markSeen(THREAD);
    looking = AWAY;
    time.pass(MERGE_MS);
    expect(shell.notices).toEqual([]);
    shell.emit(stateFrame(5, 'working'));
    shell.emit(stateFrame(6, 'idle'));
    shell.emit(stateFrame(7, 'working'));
    shell.emit(stateFrame(8, 'idle', { last_turn: 'failed' }));
    time.pass(MERGE_MS);
    expect(shell.notices).toEqual([['Fix the test', 'Turn failed']]);
    shell.emit(stateFrame(9, 'working'));
    shell.emit(stateFrame(10, 'idle', { last_turn: 'done' }));
    time.pass(MERGE_MS);
    expect(shell.notices).toEqual([
      ['Fix the test', 'Turn failed'],
      ['Fix the test', 'Your turn'],
    ]);
  });
});

describe('the calls of the page to the runner', () => {
  it('THR-114: a start over the soft limit waits; raising the limit sends it again', async () => {
    let raised = false;
    const shell = madeShell((action): Outcome => {
      if (action.call === 'raise_limit') {
        raised = true;
        return { outcome: 'limits', limits: { depth: 5, children: 10, running: 15 } };
      }
      if (action.call === 'start') return raised ? { outcome: 'started', thread: THREAD } : { outcome: 'refused', why: 'over_limit' };
      return { outcome: 'ok' };
    });
    const live = new LiveThreads(shell, () => AWAY, clock().now);
    const start = { call: 'start', program: 'codex', folder: '/w', mode: 'full_access', model: null, effort: null, prompt: 'Go' } as const;
    expect(await live.call(start)).toEqual({ ok: false, words: OVER_LIMIT });
    expect(live.overLimit).toEqual(start);
    expect(await live.raiseLimit()).toEqual({ ok: true, outcome: { outcome: 'started', thread: THREAD } });
    expect(shell.calls.map((call) => call.call)).toEqual(['start', 'raise_limit', 'start']);
    expect(live.overLimit).toBeNull();
  });

  it.each([
    ['request_gone', 'That request or queued prompt is gone: it was answered, closed or sent, or its program ended.'],
    ['from_an_agent', 'Only the person can answer a request, raise the limit, start a thread, change the list of threads, list the files of a thread, change the queue of a thread or change its model, effort or mode: this call came from a process of an agent.'],
    ['running', 'The program of that thread still runs: stop it first, then remove it from the list.'],
  ] as const)('TH14: a refusal %s of the runner without words of its own comes back in the client words', async (why, words) => {
    const live = new LiveThreads(madeShell(() => ({ outcome: 'refused', why })), () => AWAY);
    expect(await live.call({ call: 'interrupt', thread: THREAD })).toEqual({ ok: false, words });
  });

  it('TH97: a starting thread says what it waits for and for how long', () => {
    const started = new Date('2026-11-21T10:00:00Z');
    expect(waitingWords('claude_code', started, new Date('2026-11-21T10:00:42Z'))).toMatch(/^Waiting for the first answer of the program: 42 s\. Claude Code reads its sign-in first/);
    expect(waitingWords('codex', started, new Date('2026-11-21T10:03:05Z'))).toContain('3 min 5 s. Codex loads its plugins first');
  });

  it('TH98: the words of an older holder show from the list and go when a stop leaves the list without them', async () => {
    const words = 'The holder of the threads is older than the daemon.';
    let older = true;
    const shell = madeShell((action) => (action.call === 'list' ? (older ? { outcome: 'threads', threads: [], holder: words } : { outcome: 'threads', threads: [] }) : { outcome: 'ok' }));
    const live = new LiveThreads(shell, () => AWAY, clock().now);
    await live.begin();
    expect(live.holder).toBe(words);
    shell.emit(stateFrame(1, 'working'));
    older = false;
    shell.emit(stateFrame(2, 'stopped'));
    await Promise.resolve();
    await Promise.resolve();
    expect(live.holder).toBeNull();
  });

  it('TH97: a program that does not answer is refused with the words of the runner, which name its path', async () => {
    const said = 'The Codex at /opt/homebrew/bin/codex did not answer in 20 seconds.';
    const answered = ['/Applications/ChatGPT.app/codex'];
    const read = outcomeFrom({ outcome: 'refused', why: { refusal: 'program_does_not_answer', said, answered } });
    expect(read).toEqual({ outcome: 'refused', why: 'program_does_not_answer', said, answered });
    const live = new LiveThreads(madeShell(() => read ?? { outcome: 'ok' }), () => AWAY);
    expect(await live.call({ call: 'start', program: 'codex', folder: '/w', mode: 'ask', model: null, effort: null, prompt: 'hi' })).toEqual({ ok: false, words: said, answered });
  });
});

describe('the page after a reload', () => {
  it('THR-059: a replay that lasts longer than the first quiet time notifies nothing', async () => {
    const shell = madeShell();
    const time = noticeClock();
    const live = new LiveThreads(shell, () => AWAY, time.now);
    await live.begin();
    shell.link(true);
    time.pass(REPLAY_MS - 200);
    shell.emit(stateFrame(1, 'working'));
    time.pass(300);
    shell.emit(stateFrame(2, 'idle'));
    time.pass(300);
    shell.emit(askFrame(3, 'q-1'));
    expect(shell.notices).toEqual([]);
    time.pass(REPLAY_GAP_MS + 1);
    shell.emit(stateFrame(4, 'working', { open: [] }));
    shell.emit(askFrame(5, 'q-2'));
    time.pass(MERGE_MS);
    expect(shell.notices).toEqual([['Fix the test', 'Asks to run a command']]);
  });

  it('THR-114: when the raise fails, the start still waits so the dialog can say why', async () => {
    const shell = madeShell((action): Outcome => (action.call === 'raise_limit' ? { outcome: 'refused', why: 'holder' } : { outcome: 'refused', why: 'over_limit' }));
    const live = new LiveThreads(shell, () => AWAY, clock().now);
    await live.call({ call: 'start', program: 'codex', folder: '/w', mode: 'full_access', model: null, effort: null, prompt: 'Go' });
    expect((await live.raiseLimit()).ok).toBe(false);
    expect(live.overLimit).not.toBeNull();
  });

  it('TH14: a long text of the program is held to a bound', async () => {
    const shell = madeShell();
    const live = new LiveThreads(shell, () => AWAY, clock().now);
    await live.begin();
    shell.emit(stateFrame(1, 'working'));
    shell.emit(saidFrame(2, { kind: 'message', text: 'x'.repeat(TEXT_CHARS + 10), parent: null }));
    const entry = live.threads.get(THREAD)?.entries[0];
    expect(entry?.kind === 'reply' ? entry.text.length : 0).toBe(TEXT_CHARS + 1);
  });
});

describe('the @ list of the composer', () => {
  it('TH108: the files of a thread come as the runner sent them; a frame that does not read is not taken', async () => {
    const sent = outcomeFrom({ outcome: 'files', paths: [{ path: 'src', folder: true }, { path: 'src/main.rs', folder: false }], more: true });
    expect(outcomeFrom({ outcome: 'files', paths: [{ path: 'src' }] })).toBeNull();
    const asked: unknown[] = [];
    const live = new LiveThreads(
      madeShell((action) => {
        asked.push(action);
        return sent ?? { outcome: 'ok' };
      }),
      () => AWAY,
    );
    expect(await live.files(THREAD, 'main', 20)).toEqual({ ok: true, paths: [{ path: 'src', folder: true }, { path: 'src/main.rs', folder: false }], more: true });
    expect(asked).toEqual([{ call: 'files', thread: THREAD, query: 'main', most: 20 }]);
  });
});

it('TH80 keeps the exact provider turn from the local runner and treats invalid or old ancestry as absent', () => {
  const parent = '0190a000-0000-7000-8000-000000000002';
  const exact = 'provider:turn:0001';
  expect(runRowFrom(rowFrame('idle', { lineage: { parent, source_turn: exact } }))?.lineage).toEqual({ parent, sourceTurn: exact });
  for (const lineage of [undefined, { parent: THREAD, source_turn: exact }, { parent, source_turn: '' }, { parent: 'foreign', source_turn: exact }]) {
    expect(runRowFrom(rowFrame('idle', { lineage }))?.lineage).toBeNull();
  }
});

describe('the queue of a thread (TH109)', () => {
  it('reads the queued prompts and how the last turn ended; a row of an older runner has none', () => {
    const row = runRowFrom(rowFrame('working', { queued: [{ id: 'q1', text: 'Then the tests' }, { id: 2 }], last_turn: 'failed' }));
    expect(row?.queued).toEqual([{ id: 'q1', text: 'Then the tests' }]);
    expect(row?.lastTurn).toBe('failed');
    const old = runRowFrom(rowFrame('idle'));
    expect(old?.queued).toEqual([]);
    expect(old?.lastTurn).toBeNull();
  });

  it('TH110: reads the effort of a row, and a refusal of a change with the words of the runner', () => {
    expect(runRowFrom(rowFrame('idle', { effort: 'high' }))?.effort).toBe('high');
    expect(runRowFrom(rowFrame('idle', { effort: 'loud' }))?.effort).toBeNull();
    const said = 'Claude Code cannot change the effort of a session that runs.';
    expect(outcomeFrom({ outcome: 'refused', why: { refusal: 'cannot_change', said } })).toEqual({ outcome: 'refused', why: 'cannot_change', said });
  });

  it('TH104: the models of each program, for the picker; a program with none and a model that does not read are left out', () => {
    const answer = { outcome: 'models', models: [{ program: 'codex', models: [{ value: 'gpt-5.6-sol', name: 'GPT-5.6 Sol', efforts: ['low', 'high'], default_effort: 'low' }, { name: 'no value' }], at: '2026-11-21T00:00:00Z' }] };
    expect(outcomeFrom(answer)).toEqual({ outcome: 'models', models: { codex: [{ id: 'gpt-5.6-sol', label: 'GPT-5.6 Sol', efforts: ['low', 'high'], defaultEffort: 'low' }] } });
  });

  it('says a full queue in words', () => {
    expect(outcomeFrom({ outcome: 'refused', why: { refusal: 'queue_full' } })).toEqual({ outcome: 'refused', why: 'queue_full' });
  });
});

describe('the words of the update of the daemon', () => {
  it('HMD-055: the words of the update of the daemon are read at the start and again when the watch reaches the runner', async () => {
    const shell = madeShell();
    const live = new LiveThreads(shell, () => AWAY, clock().now);
    const said: (string | null)[] = [null, 'The daemon of this computer was updated from 0.9.29 to 0.10.72.'];
    live.daemonWords = () => Promise.resolve(said.shift() ?? null);
    await live.begin();
    expect(live.daemon).toBeNull();
    shell.link(true);
    await Promise.resolve();
    await Promise.resolve();
    expect(live.daemon).toBe('The daemon of this computer was updated from 0.9.29 to 0.10.72.');
    shell.link(true);
    await Promise.resolve();
    await Promise.resolve();
    expect(live.daemon, 'words said once stay on the page').toContain('0.10.72');
  });
});

describe('what the page shows before the runner answers', () => {
  it('TH61: a settle moves the row before the runner answers, and goes back when the runner refuses', async () => {
    const now = new Date('2026-11-22T21:00:00Z');
    const live = new LiveThreads(madeShell(() => ({ outcome: 'refused', why: 'request_gone' })), () => AWAY, () => now);
    const pending = live.changeListing(THREAD, { change: 'settle', on: true });
    expect(live.listings.get(THREAD)?.marks.settledAt).toEqual(now);
    expect((await pending).ok).toBe(false);
    expect(live.listings.get(THREAD)).toBeUndefined();
  });

  it('TH97: the first prompt of a thread started here shows until the runner shows its own', () => {
    const at = new Date('2026-11-22T21:00:00Z');
    const sent = { thread: THREAD, text: 'Fix the gate', at };
    expect(withSent([], sent)).toEqual([{ kind: 'prompt', at, text: 'Fix the gate', images: 0 }]);
    const own = [{ kind: 'prompt', at, text: 'Fix the gate', images: 0 }] as const;
    expect(withSent(own, sent)).toBe(own);
    expect(withSent([], null)).toEqual([]);
  });
});

it('keeps shared live threads current after the view that created the store is destroyed', async () => {
  const shell = madeShell();
  const live = new LiveThreads(shell, () => ({ front: true, chosen: THREAD }), () => NOW);
  await live.begin();
  shell.emit(stateFrame(1, 'working'));
  let store!: ThreadsStore;
  let shown: string | undefined;
  const dispose = $effect.root(() => {
    store = new ThreadsStore({ list: () => Promise.resolve([]), read: () => Promise.reject(new Error('no file')) }, null, () => NOW, live);
    store.chosen = THREAD;
    $effect(() => { shown = store.liveThread?.row.state; });
  });
  flushSync();
  expect(shown).toBe('working');
  dispose();
  shell.emit(saidFrame(2, { kind: 'message', text: 'Finished', parent: null }));
  shell.emit(stateFrame(3, 'idle'));
  expect(store.liveThread?.row.state).toBe('idle');
  expect(store.listedRows?.map((row) => row.id)).toContain(THREAD);
});
