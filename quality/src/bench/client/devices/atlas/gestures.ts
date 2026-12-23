// S24: the frames of the device map while a person drags the globe, chooses the pin of a city, turns the wheel there and drags the streets.
import type { Command } from "../../../command.ts";
import { summarise } from "../../../samples.ts";
import { launch, pinToBrowserCpus, type Browser, type Page } from "../../engine.ts";
import { lateMs } from "../../frames.ts";
import { DEVICE_ROW } from "../../screens.ts";
import { clientOptions, print, startStack, stopStack, visit, write, type Stack } from "../../stack.ts";
import { STALL_MS, startFrames, stopFrames, until } from "../../watch.ts";
import { MAP_RECORDER, PIN, settledMap } from "./drawn.ts";

const STEP_MS = 16;
const DRAG_STEPS = 60;
const DRAG_PX = 4;
/** One notch of a wheel, about a third of a zoom level: 24 of them go from the streets out to the country. */
const NOTCH_PX = 120;
const NOTCHES = 24;
const NOTCH_EVERY_MS = 70;
/** The flight to a chosen pin (`Globe.focus`) takes less. */
const FLIGHT_MS = 2500;
/** The glide after a release and the end of a zoom. */
const GLIDE_MS = 600;
/** The file that the map reads from zoom 10 on (`map/tiles.ts`). */
const STREETS = "/atlas/neighborhoods.json.gz";

interface Point {
  x: number;
  y: number;
}

/** The pin in view that has the most devices: the city of the seed, then a street of it. The middle of the globe when a zoom left no pin in view. */
const CITY = `(() => {
  const size = (pin) => Number(/, (\\d+) devices?/.exec(pin.querySelector('button').title)?.[1] ?? 0);
  const view = document.querySelector('.atlas-surface').getBoundingClientRect();
  const middle = (pin) => { const box = pin.getBoundingClientRect(); return { x: box.x + box.width / 2, y: box.y + box.height / 2 }; };
  const seen = [...document.querySelectorAll('${PIN}')].filter((pin) => pin.style.opacity !== '0').map((pin) => ({ size: size(pin), ...middle(pin) }))
    .filter(({ x, y }) => x > view.x + view.width / 2 && x < view.right - 60 && y > view.y + 160 && y < view.bottom - 100);
  return seen.sort((a, b) => b.size - a.size)[0] ?? { x: view.x + view.width * 0.74, y: view.y + view.height / 2 };
})()`;

/** A free place of the map near a point: a press on a pin would choose the pin. */
const freeNear = ({ x, y }: Point): string => `(() => {
  for (let far = 30; far < 300; far += 15) for (let turn = 0; turn < 8; turn++) {
    const [left, top] = [${x} + far * Math.cos(turn * Math.PI / 4), ${y} + far * Math.sin(turn * Math.PI / 4)];
    if (document.elementFromPoint(left, top)?.matches('.maplibregl-canvas')) return { x: left, y: top };
  }
  return null;
})()`;

async function drag(page: Page): Promise<void> {
  const city = await page.evaluate<Point>(CITY);
  const from = await page.evaluate<Point | null>(freeNear(city));
  if (from === null) throw new Error("bench: no free place on the map near the city");
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  for (let step = 1; step <= DRAG_STEPS; step++) {
    // Out and back, so that the city stays in view.
    const away = (step <= DRAG_STEPS / 2 ? step : DRAG_STEPS - step) * DRAG_PX;
    await page.mouse.move(from.x - away, from.y + away / 2);
    await Bun.sleep(STEP_MS);
  }
  await page.mouse.up();
  await Bun.sleep(GLIDE_MS);
}

async function choose(page: Page): Promise<void> {
  const city = await page.evaluate<Point>(CITY);
  await page.mouse.move(city.x, city.y);
  await page.mouse.down();
  await page.mouse.up();
  await Bun.sleep(FLIGHT_MS);
}

async function zoomOut(page: Page): Promise<void> {
  const city = await page.evaluate<Point>(CITY);
  await page.mouse.move(city.x, city.y);
  for (let notch = 0; notch < NOTCHES; notch++) {
    await page.mouse.wheel(0, NOTCH_PX);
    await Bun.sleep(NOTCH_EVERY_MS);
  }
  await Bun.sleep(GLIDE_MS);
}

/** Pins that a person sees after a gesture: 0 is a camera that went elsewhere. */
const IN_VIEW = `[...document.querySelectorAll('${PIN}')].filter((pin) => {
  const [box, view] = [pin.getBoundingClientRect(), document.querySelector('.atlas-surface').getBoundingClientRect()];
  return pin.style.opacity !== '0' && box.right > view.left && box.left < view.right && box.bottom > view.top && box.top < view.bottom;
}).length`;

type Gestures = Record<"world" | "flight" | "city" | "wheel", number[]>;

interface Handled {
  gestures: Gestures;
  counts: Record<string, number>;
}

async function handle(browser: Browser, stack: Stack): Promise<Handled> {
  const { context, page, traffic } = await visit(browser, stack.signed, { timed: true, script: MAP_RECORDER });
  try {
    await page.goto(`${stack.signed.origin}/devices`);
    await until(page, `document.querySelector(${JSON.stringify(DEVICE_ROW)}) && document.querySelector('${PIN}')`, STALL_MS);
    await page.waitForLoadState("networkidle");
    await settledMap(page, STALL_MS);
    const pinsWorld = await page.evaluate<number>(`document.querySelectorAll('${PIN}').length`);
    let drawn = 0;
    const inView: number[] = [];
    const recorded = async (act: (page: Page) => Promise<void>): Promise<number[]> => {
      await page.evaluate("window.__map.reset()");
      await startFrames(page);
      await act(page);
      const { deltas } = await stopFrames(page);
      const frames = await page.evaluate<number>("window.__map.frames.length");
      if (frames < 10) throw new Error(`bench: the map drew ${frames} frames in a gesture, so it did not move`);
      inView.push(await page.evaluate<number>(IN_VIEW));
      drawn += frames;
      return deltas;
    };
    const gestures = { world: await recorded(drag), flight: await recorded(choose), city: await recorded(drag), wheel: await recorded(zoomOut) };
    await traffic.settle();
    if (!traffic.exchanges.some((exchange) => exchange.url === STREETS)) throw new Error("bench: the flight did not come to the streets");
    if (inView.includes(0)) throw new Error("bench: a gesture left no pin in view");
    return { gestures, counts: { map_frames: drawn, pins_world: pinsWorld, pins_after: await page.evaluate<number>(`document.querySelectorAll('${PIN}').length`), pins_in_view: Math.min(...inView) } };
  } finally {
    await context.close();
  }
}

export const s24MapGestures: Command = async (root, args) => {
  const options = clientOptions(root, args, 18463);
  pinToBrowserCpus();
  const stack = await startStack(options);
  const browser = await launch(options.tree, options.browser);
  try {
    for (let run = 0; run < options.runs; run++) {
      const { gestures, counts } = await handle(browser, stack);
      const all = Object.values(gestures).flat();
      const each = Object.fromEntries(Object.entries(gestures).map(([name, deltas]) => [`${name}_p95_ms`, summarise(deltas).p95]));
      const total = { ...counts, ...each, frames: all.length, p95_ms: summarise(all).p95, worst_ms: summarise(all).max, late_ms: lateMs(all) };
      write(options, {
        metric: "s24-map-gestures", unit: "ms", samples: all, counts: total,
        clock: { start: "the first animation frame of a gesture", stop: "the end of its glide", where: `${options.browser} headless, Devices screen with the map open; a sample is the gap between two animation frames` },
        notes: ["a drag of the globe, the flight to the chosen pin of the city, a drag of its streets, and the wheel out to the country"],
      });
      print("map_gestures", all, total);
    }
    return 0;
  } finally {
    await browser.close();
    await stopStack(stack);
  }
};
