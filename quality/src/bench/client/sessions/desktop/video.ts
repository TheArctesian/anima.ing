// S65: watch a video in a remote desktop: from the first byte of a frame in the page to that frame on the screen at 30 frames a second, the pointer in the meantime, and the frames of the whole desktop one after the other.
import { clicked, onDesk, type Desk } from "../../code/desk.ts";
import { measured, type Waits } from "../../code/steps.ts";
import type { Page } from "../../engine.ts";
import { recorded } from "../../frames.ts";
import { STALL_MS, until } from "../../watch.ts";
import { atList, withList } from "../list.ts";
import { PICTURE } from "./open.ts";
import { WHOLE, WINDOW, serveDesktop } from "./screen.ts";

const FPS = 30;
const WATCH_MS = 3000;
const FRAMES = (FPS * WATCH_MS) / 1000;
/** Frames of the whole desktop, one after the other. */
const CHASED = 60;
const CONNECT = 'button[aria-label="VNC to mac-mini"]';

/** Runs in the page: a frame each 1/30 s, whatever the page drew by then. */
const PLAY = `((area) => {
  const pictures = window.__desktop.videoOf(area);
  Object.assign(window.__desktop, { drawn: [], moves: [], shown: 0 });
  const start = performance.now();
  const next = () => {
    const due = Math.min(${FRAMES}, Math.floor((performance.now() - start) * ${FPS} / 1000) + 1);
    while (window.__desktop.shown < due) window.__desktop.show(pictures[window.__desktop.shown++ % pictures.length]);
    if (window.__desktop.shown < ${FRAMES}) setTimeout(next, 4);
  };
  next();
})`;

/** Runs in the page: the next frame as soon as the one before is drawn. */
const CHASE = `((area) => {
  const pictures = window.__desktop.videoOf(area);
  const gaps = window.__gaps = [];
  let last = null;
  let at = 0;
  window.__desktop.onDrawn = () => {
    const now = performance.now();
    if (last !== null) gaps.push(now - last);
    last = now;
    if (gaps.length < ${CHASED}) window.__desktop.show(pictures[at++ % pictures.length]);
  };
  window.__desktop.show(pictures[at++]);
})`;

async function movePointer(page: Page, stop: () => boolean): Promise<Record<string, number>> {
  for (let at = 0; !stop(); at++) {
    await page.mouse.move(500 + (at % 60) * 8, 400 + (at % 40) * 5);
    await Bun.sleep(30);
  }
  return {};
}

async function watchOnce(desk: Desk): Promise<Waits> {
  const { context, page } = await withList(desk);
  try {
    await serveDesktop(page);
    await atList(page, CONNECT);
    await clicked(page, CONNECT, PICTURE, { timeout: STALL_MS });
    await Bun.sleep(500);
    await page.evaluate(`${PLAY}(${JSON.stringify(WINDOW)})`);
    const { log } = await recorded(page, WATCH_MS, (stop) => movePointer(page, stop));
    await Bun.sleep(300);
    const watched = await page.evaluate<{ drawn: { canvas: number; shown: number }[]; moves: number[] }>("({ drawn: window.__desktop.drawn, moves: window.__desktop.moves })");
    if (watched.drawn.length !== FRAMES || watched.moves.length < 2) throw new Error("bench: the video or the pointer did not reach its end");
    await page.evaluate(`${CHASE}(${JSON.stringify(WHOLE)})`);
    await until(page, `window.__gaps.length >= ${CHASED}`, STALL_MS);
    return {
      desktop_frame: watched.drawn.map((frame) => frame.shown),
      desktop_frame_decode: watched.drawn.map((frame) => frame.canvas),
      desktop_page_frame: log.deltas,
      desktop_pointer: watched.moves,
      desktop_whole_frame: await page.evaluate<number[]>("window.__gaps"),
    };
  } finally {
    await context.close();
  }
}

export const s65DesktopFrames = onDesk((desk) => measured(desk, "s65", watchOnce, {
  notes: [
    `a video of ${WINDOW.width} by ${WINDOW.height} at ${FPS} frames a second for ${WATCH_MS / 1000} s in a desktop of ${WHOLE.width} by ${WHOLE.height}, about 360 kB of instructions a frame; each of the ${FRAMES} frames was drawn`,
    "desktop_frame_decode ends when the frame is in the canvas, desktop_page_frame is each gap between two animation frames, desktop_pointer is from the move to its message",
    "desktop_whole_frame is a frame of the whole desktop, the next one given once the one before is drawn",
  ],
  clock: { start: "the first message of the frame is given to the page", stop: "the first task after the page frame that shows it" },
}), watchOnce);
