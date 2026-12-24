// S85: the page Code that nobody touches while three programs work: the processor time of its process in a minute, while they say nothing and while each says something each second.
import { onDesk, openTalk, sit, type Desk } from "../code/desk.ts";
import { begin } from "../code/stream.ts";
import { TYPICAL, WORKERS, nextSeq, worldOf } from "../code/world.ts";
import { print, write } from "../stack.ts";
import { STALL_MS, until } from "../watch.ts";
import { COUNT_WAKES, minuteOf, pageProcesses, processOf } from "./minute.ts";

/** The longest timer of the page: its reads of the other nodes each 30 s. */
const WINDOW_MS = 30_000;
const CALM_MS = 5000;
const AT_WORK = [TYPICAL, ...WORKERS.slice(0, 2)];
const world = worldOf(AT_WORK);

/** Runs in the page: a call of a tool, its output, then a part of an answer, one of them in each thread each second. */
const TALK = `(() => {
  const threads = ${JSON.stringify(AT_WORK.map((talk) => ({ id: talk.id, seq: nextSeq(talk) + 2 })))};
  let round = 0;
  window.__said = 0;
  setInterval(() => {
    const id = 'idle-' + Math.floor(round / 3);
    const event = [
      { kind: 'tool_call', id, name: 'Bash', input: '{"command":"cargo test -p anima-hub part_' + round + '"}' },
      { kind: 'tool_output', id, output: 'test result: ok. 12 passed; 0 failed', failed: false },
      { kind: 'text_delta', text: 'The test of part ' + round + ' passes. ' },
    ][round % 3];
    for (const thread of threads) {
      window.dispatchEvent(new CustomEvent('gallery-runner-update', { detail: { thread: thread.id, seq: thread.seq++, change: 'said', event } }));
      window.__said++;
    }
    round++;
  }, 1000);
})()`;

async function watchOnce(desk: Desk): Promise<void> {
  const { browser } = desk.options;
  const others = pageProcesses(browser);
  const { context, page, traffic } = await sit(desk, world, { script: COUNT_WAKES });
  try {
    const pid = processOf(others, browser);
    await openTalk(page, TYPICAL);
    for (const talk of AT_WORK) await page.evaluate(begin(talk));
    await until(page, `document.querySelector('[aria-label="Conversation"]').textContent.includes('Write the whole answer.')`, STALL_MS);
    await until(page, `document.querySelector('aside.inbox button[aria-controls$="-working"]')`, STALL_MS);
    await Bun.sleep(CALM_MS);
    const quiet = await minuteOf(page, traffic, pid, WINDOW_MS);
    await page.evaluate(TALK);
    await Bun.sleep(CALM_MS);
    const talking = await minuteOf(page, traffic, pid, WINDOW_MS);
    const said = await page.evaluate<boolean>(`document.querySelector('[aria-label="Conversation"]').textContent.includes('The test of part 20 passes.')`);
    if (!said) throw new Error("bench: the words of the program are not in the thread");
    for (const [name, { cpuMs, counts }] of Object.entries({ idle_code: quiet, idle_code_talking: talking })) {
      write(desk.options, {
        metric: `s85-${name.replaceAll("_", "-")}`, unit: "ms", samples: [cpuMs], counts,
        clock: { start: "5 s after the programs began", stop: `${WINDOW_MS / 1000} s later, scaled to a minute`, where: `the processor time of the page's process, ${browser} headless, in-browser synthetic hub and stand-in shell` },
        notes: ["500 threads known to the runner, one open, three at work; talking is one update a second of each thread, a rate that is assumed", "the processes for the network and the graphics are not inside"],
      });
      print(name, [cpuMs], counts);
    }
  } finally {
    await context.close();
  }
}

export const s85IdleCode = onDesk(watchOnce, () => Promise.resolve());
