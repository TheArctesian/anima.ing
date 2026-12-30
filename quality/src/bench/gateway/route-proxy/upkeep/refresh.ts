// W26: the processor time of the route proxy for one more read of a table that did not change, with 1, 100 and 1,000 names, and the growth
// of its memory from the second read to the last. The three proxies run side by side, and nobody visits them.
import type { Command } from "../../../command.ts";
import { numberOf, valueOf } from "../../../arguments.ts";
import { commitOf } from "../../../count/tree.ts";
import { fineProcessorMs } from "../../../cpu-clock.ts";
import { memoryOf } from "../../../hub/memory.ts";
import { sleep } from "../../../processes.ts";
import { record } from "../../../run-record.ts";
import { summarise } from "../../../samples.ts";
import { echo } from "../applications.ts";
import { certifyTogether } from "../certificates.ts";
import { ANY_NAME, publicNames } from "../names.ts";
import { behindProxy } from "../serving.ts";

const TABLES = [1, 100, 1000];
/** The clock is read this long after a table was given. A proxy that reads more often has read more tables by then, and the time is shared among them. */
const AFTER_TABLE_MS = 5000;

interface Reads {
  names: number;
  processor: number[];
  memoryKiB: number[];
}

async function readAgain(tree: string, count: number, refreshes: number): Promise<Reads> {
  const names = certifyTogether(publicNames(count), ANY_NAME);
  return behindProxy(tree, { names, application: echo }, async (hub, { pid }) => {
    const reads: Reads = { names: count, processor: [], memoryKiB: [] };
    await sleep(AFTER_TABLE_MS);
    let before = fineProcessorMs(pid);
    let given = hub.tablesGiven();
    for (let at = 0; at < refreshes; at++) {
      await hub.nextTable();
      await sleep(AFTER_TABLE_MS);
      const after = fineProcessorMs(pid);
      const tables = hub.tablesGiven();
      reads.processor.push((after - before) / (tables - given));
      reads.memoryKiB.push(memoryOf(pid).vmRssKiB);
      before = after;
      given = tables;
    }
    return reads;
  });
}

export const proxyRefresh: Command = async (root, args) => {
  const tree = valueOf(args, "--tree") ?? root;
  const refreshes = numberOf(args, "--refreshes", 5);
  const all = await Promise.all(TABLES.map((count) => readAgain(tree, count, refreshes)));
  for (const { names, processor, memoryKiB } of all) {
    const [first = 0, last = 0] = [memoryKiB.at(0), memoryKiB.at(-1)];
    const path = record({
      metric: `w26-proxy-refresh-${names}`,
      commit: commitOf(tree, "HEAD"),
      unit: "ms",
      clock: { start: "5 s after a table was given", stop: "5 s after the next one was given, divided by the tables given between", where: "the proxy process, user and system time" },
      samples: processor,
      counts: { names, memory_after_second_read_kib: first, memory_after_last_read_kib: last },
      notes: ["each name has the same certificate of 1 link with a P-256 key; a public one has 2 or 3 links"],
    });
    console.log(`w26-proxy-refresh-${names}: ${processor.map((ms) => ms.toFixed(2)).join(" ")} ms, ${memoryKiB.join(" ")} KiB -> ${path}`);
    console.log(`METRIC proxy_refresh_${names} ${summarise(processor).median.toFixed(3)} ms`);
    console.log(`METRIC proxy_refresh_growth_${names} ${((last - first) / 1024).toFixed(2)} MB`);
  }
  return 0;
};
