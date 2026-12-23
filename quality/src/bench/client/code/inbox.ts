// S56: frame gaps while the wheel turns over the thread list of Code and ten programs work: 50 updates a second and a change of state each second; the control is the same wheel with none.
import { besideControl, frameCounts, recorded, scroll } from "../frames.ts";
import type { Page } from "../engine.ts";
import { print, write } from "../stack.ts";
import { STALL_MS, until } from "../watch.ts";
import { onDesk, openTalk, sit, type Desk } from "./desk.ts";
import { TYPICAL, WORKERS, nextSeq, runningRow, worldOf } from "./world.ts";

const WINDOW_MS = 5000;
const EVERY_MS = 20;
const STATE_EVERY = 50;
/** Of five updates of a thread: a call of a tool, its output, and three parts of an answer. */
const STEPS = 5;
/** "Show 25 more" of the shelf Settled. */
const PAGES = 2;
const LIST = 'ul[aria-label="Threads"]';
const ROWS = "document.querySelectorAll('aside.inbox li.row').length";

const plain = worldOf([TYPICAL, ...WORKERS]);
const world = { ...plain, running: [runningRow(TYPICAL, "idle"), ...WORKERS.map((talk) => runningRow(talk, "working"))] };

/** Runs in the page: each update at its time, late when the page is busy, as the events of the shell come. */
const START = `(() => {
  const workers = ${JSON.stringify(WORKERS.map((talk) => ({ id: talk.id, seq: nextSeq(talk), working: runningRow(talk, "working"), idle: runningRow(talk, "idle") })))};
  const sent = { updates: 0, states: 0, moves: 0, on: true };
  window.__inbox = sent;
  const send = (worker, change) => window.dispatchEvent(new CustomEvent('gallery-runner-update', { detail: { thread: worker.id, seq: worker.seq++, ...change } }));
  const said = (worker, event) => send(worker, { change: 'said', event });
  // A program that waits for the person says nothing.
  const step = (worker, round) => {
    if (worker.waits) return;
    const id = 'work-' + (round - (round % ${STEPS}));
    if (round % ${STEPS} === 0) said(worker, { kind: 'tool_call', id, name: 'Bash', input: '{"command":"cargo test -p anima-hub part_' + round + '"}' });
    else if (round % ${STEPS} === 1) said(worker, { kind: 'tool_output', id, output: 'test result: ok. 12 passed; 0 failed', failed: false });
    else said(worker, { kind: 'text_delta', text: 'The test of part ' + round + ' passes. ' });
  };
  const flip = (count) => {
    const worker = workers[Math.floor(count / 2) % workers.length];
    const state = count % 2 === 0 ? 'idle' : 'working';
    worker.waits = state === 'idle';
    send(worker, { change: 'state', state, row: worker[state] });
    sent.states++;
  };
  new MutationObserver((list) => { sent.moves += list.filter((one) => one.type === 'childList').length; }).observe(document.querySelector('${LIST}'), { childList: true, subtree: true });
  const start = performance.now();
  const next = () => {
    while (sent.on && performance.now() - start >= sent.updates * ${EVERY_MS}) {
      step(workers[sent.updates % workers.length], Math.floor(sent.updates / workers.length));
      if (sent.updates % ${STATE_EVERY} === 0) flip(sent.states);
      sent.updates++;
    }
    if (sent.on) setTimeout(next, Math.max(0, start + sent.updates * ${EVERY_MS} - performance.now()));
  };
  next();
})()`;

/** The shelves Working and Settled open, with the older threads that a person asked for. */
async function unfold(page: Page): Promise<void> {
  for (const shelf of ["working", "settled"]) await page.click(`aside.inbox button[aria-controls$="-${shelf}"][aria-expanded="false"]`, { timeout: STALL_MS });
  for (let at = 0; at < PAGES; at++) {
    const before = await page.evaluate<number>(ROWS);
    await page.click("aside.inbox button.more", { timeout: STALL_MS });
    await until(page, `${ROWS} > ${before}`, STALL_MS);
  }
}

async function scrollOnce(desk: Desk): Promise<void> {
  const { context, page } = await sit(desk, world);
  try {
    await openTalk(page, TYPICAL);
    await unfold(page);
    const turn = (stop: () => boolean): Promise<Record<string, number>> => scroll(page, stop, LIST, { x: 120, y: 500 });
    const idle = await recorded(page, WINDOW_MS, turn);
    const busy = await recorded(page, WINDOW_MS, async (stop) => {
      await page.evaluate(START);
      const moved = await turn(stop);
      const sent = await page.evaluate<Record<string, number>>("(window.__inbox.on = false, { updates_sent: window.__inbox.updates, states_sent: window.__inbox.states, list_changes: window.__inbox.moves })");
      return { ...moved, ...sent };
    });
    if (busy.driven["scrolled_px"] === 0 || busy.driven["list_changes"] === 0) throw new Error(`bench: the list stood still: ${JSON.stringify(busy.driven)}`);
    const counts = { ...frameCounts(busy.log), ...busy.driven, rows: await page.evaluate<number>(ROWS), window_wall_ms: busy.wallMs, ...besideControl(busy.log, idle.log) };
    write(desk.options, {
      metric: "s56-inbox-scroll", unit: "ms", samples: busy.log.deltas, counts,
      clock: { start: "the first animation frame after the recorder starts", stop: `${WINDOW_MS / 1000} s later`, where: `${desk.options.browser} headless, in-browser synthetic hub and stand-in shell; a sample is the gap between two animation frames` },
      notes: ["500 threads known to the runner, 200 on the page, ten at work; the control is the same wheel with no update"],
    });
    print("inbox_scroll", busy.log.deltas, counts);
  } finally {
    await context.close();
  }
}

export const s56InboxScroll = onDesk(scrollOnce, () => Promise.resolve());
