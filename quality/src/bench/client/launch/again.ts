// S1 again: the app opened again in a browser that has its files, from the start of the navigation to the first device row shown.
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { Command } from "../../command.ts";
import { pinToBrowserCpus, signedProfile, type BrowserContext } from "../engine.ts";
import { DEVICE_ROW } from "../screens.ts";
import { clientOptions, print, startStack, stopStack, write, type ClientOptions, type Stack } from "../stack.ts";
import { countsOf, watchTraffic } from "../traffic.ts";
import { STALL_MS, install, painted, sampled } from "../watch.ts";

/** An entry with no more than this came from the cache: 300 is what a browser reports for the headers alone. */
const HEADERS_ONLY = 300;
const FROM_CACHE = `(() => {
  const files = performance.getEntriesByType('resource').filter((entry) => entry.name.includes('/_app/'));
  return { files: files.length, files_from_cache: files.filter((entry) => entry.transferSize <= ${HEADERS_ONLY}).length };
})()`;

interface Again {
  ms: number;
  counts: Record<string, number>;
}

async function openAgain(context: BrowserContext, origin: string, timed: boolean): Promise<Again> {
  const page = await context.newPage();
  try {
    const traffic = watchTraffic(page, !timed);
    await page.goto(`${origin}/`, { waitUntil: "commit" });
    const { shown } = await painted(page, STALL_MS);
    await page.waitForLoadState("networkidle");
    await traffic.settle();
    const cache = await page.evaluate<Record<string, number>>(FROM_CACHE);
    return { ms: shown, counts: { ...countsOf(traffic.exchanges, traffic.socket), ...cache } };
  } finally {
    await page.close();
  }
}

/** Two launches fill the cache of a new profile; then each sample is a new page; the counts are of one more, which is not timed. */
async function samplesOf(options: ClientOptions, stack: Stack): Promise<{ samples: number[]; counts: Record<string, number> }> {
  const profile = mkdtempSync(join(tmpdir(), "anima-bench-profile-"));
  const context = await signedProfile(options.tree, options.browser, profile, stack.signed);
  try {
    await install(context, DEVICE_ROW);
    const once = (timed: boolean) => (): Promise<Again> => openAgain(context, stack.signed.origin, timed);
    await sampled(2, once(true));
    const { all, stalls } = await sampled(options.samples, once(true));
    const [counted] = (await sampled(1, once(false))).all;
    const samples = all.map((one) => one.ms);
    const counts: Record<string, number> = { ...counted?.counts, stalls };
    if ((counts["files_from_cache"] ?? 0) < (counts["files"] ?? 0) / 2) throw new Error("bench: the browser kept too few files in its cache for a warm launch");
    return { samples, counts };
  } finally {
    await context.close();
    rmSync(profile, { recursive: true, force: true });
  }
}

export const s1LaunchAgain: Command = async (root, args) => {
  const options = clientOptions(root, args, 18456);
  pinToBrowserCpus();
  const stack = await startStack(options);
  try {
    for (let run = 0; run < options.runs; run++) {
      const { samples, counts } = await samplesOf(options, stack);
      write(options, {
        metric: "s1-launch-again", unit: "ms", samples, counts,
        clock: { start: "navigation start of the document, in a context that opened the app before", stop: `the first task after the frame of the first \`${DEVICE_ROW}\``, where: `${options.browser} headless in the page, loopback` },
      });
      print("launch_warm", samples, counts);
    }
    return 0;
  } finally {
    await stopStack(stack);
  }
};
