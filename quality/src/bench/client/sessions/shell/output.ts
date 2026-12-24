// S63: from the key Enter to the last line of a large output on the screen: 50 MB as fast as a link of 1 Gbit/s gives it, and 10 MB at once, with the frame gaps of the first.
import { onDesk, type Desk } from "../../code/desk.ts";
import { measured, type Waits } from "../../code/steps.ts";
import { startFrames, stopFrames } from "../../watch.ts";
import { GIGABIT, atShell, printed } from "./shell.ts";

/** In MB. The page skips output once 16 MB wait (`HIGH_WATER_BYTES`), so the second run stays below that. */
const [LONG, AT_ONCE] = [50, 10];

async function printOnce(desk: Desk): Promise<Waits> {
  const { context, page } = await atShell(desk);
  try {
    await startFrames(page);
    const long = await printed(page, { logs: LONG, rate: GIGABIT });
    const { deltas } = await stopFrames(page);
    const skipped = await page.evaluate<boolean>("document.querySelector('.cover') !== null");
    if (skipped) throw new Error("bench: the page skipped some of the output");
    const atOnce = await printed(page, { logs: AT_ONCE, rate: null });
    return { terminal_output: long.shown, terminal_output_after_last_byte: long.afterLast, terminal_output_frame: deltas, terminal_output_at_once: atOnce.shown };
  } finally {
    await context.close();
  }
}

export const s63TerminalOutput = onDesk((desk) => measured(desk, "s63", printOnce, {
  notes: [
    `${LONG} MB take ${Math.round((LONG * 1024 * 1024) / GIGABIT)} ms on the link alone, which terminal_output holds; terminal_output_after_last_byte is what the page adds`,
    `terminal_output_at_once is ${AT_ONCE} MB with no wait for a link`,
    "terminal_output_frame is each gap between two animation frames while the 50 MB come",
  ],
  clock: { start: "the keydown event of Enter", stop: "the first task after the frame that draws the last line" },
}), printOnce);
