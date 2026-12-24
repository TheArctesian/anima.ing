// S62: from a key to its echo on the screen in an SSH session: with only the prompt, and with a full screen and the 5,000 lines that the page keeps above it.
import { onDesk, type Desk } from "../../code/desk.ts";
import { measured, type Waits } from "../../code/steps.ts";
import type { Page } from "../../engine.ts";
import { untilDrawn } from "../drawn.ts";
import { atShell, printed } from "./shell.ts";

const KEYS = 40;

/** Each pause moves the key to a different part of a frame. */
async function echoes(page: Page): Promise<number[]> {
  await page.evaluate("window.__drawn.last = 0");
  await page.keyboard.press("x");
  await Bun.sleep(200);
  const cells = await page.evaluate<number>("window.__drawn.last");
  const waits: number[] = [];
  for (let at = 1; at <= KEYS; at++) {
    await Bun.sleep(40 + (at % 7) * 3);
    waits.push(await untilDrawn(page, cells + at, "keyed", () => page.keyboard.press("x")));
  }
  return waits;
}

async function typeOnce(desk: Desk): Promise<Waits> {
  const { context, page } = await atShell(desk);
  try {
    const short = await echoes(page);
    await printed(page, { logs: 1, rate: null });
    // Back to a line of its own, so that the keys do not reach the end of the line.
    await page.evaluate("window.__shell.prompt()");
    await Bun.sleep(200);
    return { terminal_typing: await echoes(page), terminal_typing_empty: short };
  } finally {
    await context.close();
  }
}

export const s62TerminalTyping = onDesk((desk) => measured(desk, "s62", typeOnce, {
  notes: [`${KEYS} keys for each sample, one after the echo of the other`, "the far end of the tunnel is in the page and echoes at once: the network, the hub and the device are not inside"],
  clock: { start: "the keydown event", stop: "the first task after the frame that draws the letter" },
}), typeOnce);
