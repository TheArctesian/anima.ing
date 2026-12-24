// S86: the loop of a builder computer, from the source of the measured tree in the engine of the browser: a minute of waiting, and the 20,000 log lines of a job.
import { join } from "node:path";
import type { Command } from "../../command.ts";
import { launch, pinToBrowserCpus, type Page } from "../engine.ts";
import { clientOptions, print, write } from "../stack.ts";

const LINES = 20_000;
/** The lines that come between two reports. */
const BURST = 2000;
/** The polls of a minute, and those that are timed: one takes less than a step of the page's clock. */
const POLLS = 3;
const PASSES = 30_000;

interface Loop {
  waitMs: number;
  waiting: number;
  reportMs: number;
  sent: number;
  reports: number;
}

async function loopOf(tree: string): Promise<string> {
  const built = await Bun.build({ entrypoints: [join(tree, "apps", "client", "src", "lib", "builds", "loop.ts")], target: "browser", format: "esm", minify: true });
  const [output] = built.outputs;
  if (output === undefined) throw new Error("bench: the loop of the builder gave no script");
  return Buffer.from(await output.arrayBuffer()).toString("base64");
}

/** Runs in the page. The ports answer at once; a sleep is the next task, so that no time is spent asleep. */
const RUN = `(async (loop) => {
  const seen = { waiting: 0, sent: 0, reports: 0 };
  const next = () => new Promise((resolve) => { const channel = new MessageChannel(); channel.port1.onmessage = () => { channel.port1.close(); resolve(); }; channel.port2.postMessage(null); });
  let listener = () => undefined;
  const line = (at) => at % 5 === 0 ? 'warning: unused variable: part_' + at + ' in https://example.invalid/src/lib.rs?line=' + at : '   Compiling anima-part-' + at + ' v0.8.26 (/Users/you/builder/clone/crates/part-' + at + ')';
  const ports = {
    api: {
      claim: async () => ({ ok: true, value: null }),
      report: async (id, report) => { seen.sent += report.logLines.length; seen.reports++; return { ok: true, value: null }; },
    },
    shell: {
      checkTools: async () => ({ os: 'MACOS', arch: 'AARCH64', missing: [] }),
      checkout: async () => undefined,
      runGates: async () => { for (let at = 0; at < ${LINES}; at++) { listener(line(at)); if (at % ${BURST} === ${BURST - 1}) await next(); } },
      bundle: async () => { throw new Error('the job ends here'); },
      cancel: async () => undefined,
      onLine: async (hears) => { listener = hears; return () => undefined; },
    },
    secrets: () => ['synthetic-builder-token-not-a-secret', 'synthetic-operator-token-not-a-secret'],
    sleep: next, now: () => new Date(), onStatus: (status) => { if (status.kind === 'waiting') seen.waiting++; },
  };
  const waitFrom = performance.now();
  for (let pass = 0; pass < ${PASSES}; pass++) await loop.builderPass(ports);
  const reportFrom = performance.now();
  await loop.buildJob({ id: 'job', target: 'MACOS_UNIVERSAL', version: '0.8.27', commit: '0'.repeat(40) }, ports);
  return { waitMs: reportFrom - waitFrom, reportMs: performance.now() - reportFrom, ...seen };
})`;

async function loopOnce(page: Page, script: string): Promise<Loop> {
  const ran = await page.evaluate<Loop>(`import('data:text/javascript;base64,${script}').then(${RUN})`);
  if (ran.waiting !== PASSES || ran.sent !== LINES) throw new Error(`bench: ${ran.waiting} passes and ${ran.sent} lines`);
  return ran;
}

export const s86BuilderLoop: Command = async (root, args) => {
  const options = clientOptions(root, args, 0);
  pinToBrowserCpus();
  const script = await loopOf(options.tree);
  const browser = await launch(options.tree, options.browser);
  try {
    const page = await (await browser.newContext({})).newPage();
    await loopOnce(page, script);
    for (let run = 0; run < options.runs; run++) {
      const all: Loop[] = [];
      for (let sample = 0; sample < options.samples; sample++) all.push(await loopOnce(page, script));
      const clock = { start: "the first pass, or the claimed job", stop: "the last pass, or the last report", where: `${options.browser} headless in the page` };
      const notes = ["the shell and the hub are stand-ins that answer at once, and no sleep takes time: only the script of the loop is inside, not its requests"];
      const waits = all.map((one) => (one.waitMs / PASSES) * POLLS);
      write(options, { metric: "s86-builder-wait", unit: "ms", clock, samples: waits, counts: { passes_timed: PASSES }, notes: [...notes, `a minute has ${POLLS} polls`] });
      print("builder_wait", waits, { passes_timed: PASSES });
      const counts = { lines: LINES, reports: all.at(-1)?.reports ?? 0 };
      write(options, { metric: "s86-builder-report", unit: "ms", clock, samples: all.map((one) => one.reportMs), counts, notes: [...notes, `${BURST} lines come between two reports`] });
      print("builder_report", all.map((one) => one.reportMs), counts);
    }
    return 0;
  } finally {
    await browser.close();
  }
};
