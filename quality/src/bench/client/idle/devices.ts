// S84: a full page Devices that nobody touches, on the screen and hidden: the processor time of its process in a minute. Use it with
// `--seed readings,still --settle-ms 40000`: the check results of the hub reach their steady rate about half a minute after its start.
import { numberOf } from "../../arguments.ts";
import type { Command } from "../../command.ts";
import { launch, pinToBrowserCpus, type Browser } from "../engine.ts";
import { DEVICE_ROW } from "../screens.ts";
import { clientOptions, print, startStack, stopStack, visit, write, type ClientOptions, type Stack } from "../stack.ts";
import { STALL_MS, sampled, until } from "../watch.ts";
import { COUNT_WAKES, minuteOf, pageProcesses, processOf, type Rest } from "./minute.ts";

/** Twice the longest timer of the page, the 15 s of the shared map. */
const WINDOW_MS = 30_000;
/** The page ends its first work, or what it does when its window goes away. */
const CALM_MS = 5000;

async function watchOnce(options: ClientOptions, browser: Browser, stack: Stack, windowMs: number): Promise<Record<string, Rest>> {
  const others = pageProcesses(options.browser);
  const { context, page, traffic } = await visit(browser, stack.signed, { timed: true, script: COUNT_WAKES });
  try {
    await page.goto(`${stack.signed.origin}/devices`);
    await until(page, `document.querySelector(${JSON.stringify(DEVICE_ROW)})`, STALL_MS);
    await page.waitForLoadState("networkidle");
    const pid = processOf(others, options.browser);
    await Bun.sleep(CALM_MS);
    const shown = await minuteOf(page, traffic, pid, windowMs);
    await page.evaluate("window.__hide(true)");
    await Bun.sleep(CALM_MS);
    return { idle_devices: shown, idle_devices_hidden: await minuteOf(page, traffic, pid, windowMs) };
  } finally {
    await context.close();
  }
}

export const s84IdleDevices: Command = async (root, args) => {
  const options = clientOptions(root, args, 18494);
  const windowMs = numberOf(args, "--window-ms", WINDOW_MS);
  pinToBrowserCpus();
  const stack = await startStack(options);
  const browser = await launch(options.tree, options.browser);
  try {
    for (let run = 0; run < options.runs; run++) {
      const { all, stalls } = await sampled(1, () => watchOnce(options, browser, stack, windowMs));
      for (const [name, { cpuMs, counts: seen }] of all.flatMap(Object.entries<Rest>)) {
        const counts = { ...seen, stalls };
        write(options, {
          metric: `s84-${name.replaceAll("_", "-")}`, unit: "ms", samples: [cpuMs], counts,
          clock: { start: "5 s after the page was idle, or was told that it is hidden", stop: `${windowMs / 1000} s later, scaled to a minute`, where: `the processor time of the page's process, ${options.browser} headless` },
          notes: [
            "no daemon pushes; the results of the checks of the whole fleet still come, as in each ordinary minute (socket_frames_in); their probes have no way out, so each result is a failure",
            "hidden is what the page is told: a real web view also slows the timers of a hidden window; the processes for the network and the graphics are not inside",
          ],
        });
        print(name, [cpuMs], counts);
      }
    }
    return 0;
  } finally {
    await browser.close();
    await stopStack(stack);
  }
};
