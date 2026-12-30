// S108: a full page Devices that lost its hub for 5 s and for 60 s: from the hub that can be reached again to the first live value on the screen.
// Use it with `--seed readings,still,undue --settle-ms 10000`: the results of 10,000 checks keep each page at a whole core, and five such pages wait for each other.
import type { Command } from "../../command.ts";
import { summarise } from "../../samples.ts";
import { meteredDevices } from "../delay.ts";
import { launch, pinToBrowserCpus, type Browser, type Page } from "../engine.ts";
import { enrolDevices, wallNow, type Pusher } from "../push.ts";
import { DEVICE_ROW } from "../screens.ts";
import { clientOptions, print, startStack, stopStack, visit, write, type Stack, type Visit } from "../stack.ts";
import { STALL_MS, Stalled, until } from "../watch.ts";
import { doorTo, type Door } from "./door.ts";

/** A hub that starts again, and a computer that changes its network. */
const OUTAGES = { short: 5000, long: 60_000 };
/**
 * The random value of each page. The waits of the back-off depend on it, so one value would time one lucky or unlucky moment; these stand for the
 * whole range, and are the same for each tree.
 */
const JITTERS = [0.1, 0.3, 0.5, 0.7, 0.9];
/** The longest wait of the back-off, 36 s, and the work after it. */
const RETURN_MS = 45_000;
/** Each device takes a point every 10 s at most, so this many are enough for the pace below. */
const DEVICES = 50;
/** A page takes about 150 ms for one live value, so a faster pace would time its queue. */
const PUSH_EVERY_MS = 250;
const LOOK_EVERY_MS = 20;
const CALM_MS = 3000;

/**
 * `lose(jitter)` notes the processor values on the screen and sets the random value until the socket is back; the ids of the subscriptions, which are
 * random too, were made before. `shownAt` is the first task after the frame in which one of the values is another one.
 */
const RETURN_WATCH = `(() => {
  const now = () => performance.timeOrigin + performance.now();
  const random = Math.random;
  const watch = { tries: [], ackAt: null, shownAt: null, jitter: null };
  // The client keeps the function that it finds at its start.
  Math.random = () => watch.jitter ?? random();
  const Native = window.WebSocket;
  window.WebSocket = class extends Native {
    constructor(...given) {
      super(...given);
      watch.tries.push(now());
      this.addEventListener('message', ({ data }) => {
        if (watch.ackAt !== null || typeof data !== 'string' || !data.includes('"connection_ack"')) return;
        watch.ackAt = now();
        watch.jitter = null;
      });
    }
  };
  watch.lose = (jitter) => {
    const meters = new Map([...document.querySelectorAll('tbody tr .meter.cpu[aria-valuenow]')].map((meter) => [meter, meter.getAttribute('aria-valuenow')]));
    watch.tries = [];
    watch.ackAt = watch.shownAt = null;
    watch.jitter = jitter;
    const observer = new MutationObserver((changes) => {
      if (!changes.some(({ target }) => meters.has(target) && meters.get(target) !== target.getAttribute('aria-valuenow'))) return;
      observer.disconnect();
      requestAnimationFrame(() => {
        const after = new MessageChannel();
        after.port1.onmessage = () => { watch.shownAt = now(); after.port1.close(); };
        after.port2.postMessage(null);
      });
    });
    observer.observe(document.body, { subtree: true, attributes: true, attributeFilter: ['aria-valuenow'] });
    return meters.size;
  };
  window.__return = watch;
})();`;

interface Seen {
  tries: number[];
  ackAt: number | null;
  shownAt: number | null;
  visibility: string;
}

export interface Return {
  /** From the open door to the first live value on the screen, and its three parts. */
  shown: number;
  timerWait: number;
  connect: number;
  afterAck: number;
  tries: number;
}

/** The parts of one return (ms); pure. The last try is the one that the hub answered. */
export function returnOf(openAt: number, { tries, ackAt, shownAt }: { tries: number[]; ackAt: number; shownAt: number }): Return {
  const answered = tries.filter((at) => at <= ackAt).at(-1) ?? Number.NaN;
  return { shown: shownAt - openAt, timerWait: answered - openAt, connect: ackAt - answered, afterAck: shownAt - ackAt, tries: tries.length };
}

const seenOf = (page: Page): Promise<Seen> =>
  page.evaluate<Seen>("({ tries: window.__return.tries, ackAt: window.__return.ackAt, shownAt: window.__return.shownAt, visibility: document.visibilityState })");

const lose = (pages: Page[], jitters: (number | null)[]): Promise<number[]> =>
  Promise.all(pages.map((page, at) => page.evaluate<number>(`window.__return.lose(${jitters[at] ?? null})`)));

/** The live values of one run: `turn` goes on through its outages, so that no device reports twice in its 10 s. */
interface Source {
  pusher: Pusher;
  turn: number;
}

/** A live value at once and then at the pace, on the device that waited longest, while a page that has its connection shows none yet. */
async function pushUntilShown(pages: Page[], source: Source, connected: boolean): Promise<Seen[]> {
  const deadline = wallNow() + RETURN_MS;
  let nextAt = 0;
  for (;;) {
    const seen = await Promise.all(pages.map(seenOf));
    if (seen.every(({ shownAt }) => shownAt !== null)) return seen;
    if (wallNow() > deadline) throw new Stalled(`bench: ${seen.filter(({ shownAt }) => shownAt === null).length} pages show no live value ${RETURN_MS} ms after the hub was back`);
    const waiting = seen.some(({ ackAt, shownAt }) => shownAt === null && (connected || ackAt !== null));
    if (waiting && wallNow() >= nextAt) {
      nextAt = wallNow() + PUSH_EVERY_MS;
      const { pusher } = source;
      const at = source.turn++;
      const { ok } = await pusher.one(at % pusher.devices.length, Math.floor(at / pusher.devices.length) % 2 === 0 ? 83 : 11);
      if (!ok) throw new Error("bench: the hub refused a live value");
    }
    await Bun.sleep(LOOK_EVERY_MS);
  }
}

async function loseAndReturn(pages: Page[], door: Door, source: Source, outageMs: number): Promise<Return[]> {
  const meters = await lose(pages, JITTERS);
  if (meters.some((count) => count === 0)) throw new Error("bench: a page shows no processor value");
  await door.shut();
  await Bun.sleep(outageMs);
  const openAt = await door.open();
  const seen = await pushUntilShown(pages, source, false);
  return seen.map(({ tries, ackAt, shownAt, visibility }) => {
    if (ackAt === null || shownAt === null || shownAt < openAt || ackAt < openAt) throw new Error("bench: a page shows a live value without a new connection");
    if (visibility !== "visible") throw new Error("bench: a page is hidden, so its retry is not that of a window on the screen");
    return returnOf(openAt, { tries, ackAt, shownAt });
  });
}

async function openPages(browser: Browser, stack: Stack): Promise<Visit[]> {
  const visits: Visit[] = [];
  while (visits.length < JITTERS.length) {
    const one = await visit(browser, stack.signed, { firstSelector: DEVICE_ROW, script: RETURN_WATCH, timed: true });
    visits.push(one);
    await one.page.goto(`${stack.signed.origin}/devices`);
    await until(one.page, "window.__bench.painted !== null", STALL_MS);
    await one.page.waitForLoadState("networkidle");
  }
  return visits;
}

const mean = (values: number[]): number => values.reduce((sum, value) => sum + value, 0) / values.length;
const rounded = (value: number): number => Math.round(value * 10) / 10;

export const s108LiveReconnect: Command = async (root, args) => {
  const options = clientOptions(root, args, 18508);
  // The pages know the hub by the port of the door; the harness pushes to the hub itself.
  const publicPort = options.port + 1;
  pinToBrowserCpus();
  const door = doorTo(publicPort, options.port);
  const stack = await startStack({ ...options, publicPort });
  const browser = await launch(options.tree, options.browser);
  try {
    await door.open();
    const pusher = await enrolDevices(stack, await meteredDevices(browser, stack, DEVICES));
    if (pusher.devices.length < DEVICES) throw new Error(`bench: ${pusher.devices.length} devices of the first page can report, ${DEVICES} are needed`);
    for (let run = 0; run < options.runs; run++) {
      const visits = await openPages(browser, stack);
      const pages = visits.map(({ page }) => page);
      const source: Source = { pusher, turn: 0 };
      try {
        // A value that comes before the hub is lost: the pages are subscribed.
        await lose(pages, JITTERS.map(() => null));
        await pushUntilShown(pages, source, true);
        const returns: Record<string, Return[]> = {};
        for (const [name, outageMs] of Object.entries(OUTAGES)) {
          await Bun.sleep(CALM_MS);
          returns[name] = await loseAndReturn(pages, door, source, outageMs);
        }
        const all = Object.values(returns).flat();
        const samples = all.map(({ shown }) => shown);
        const counts = {
          ...Object.fromEntries(Object.entries(returns).flatMap(([name, some]) => [
            [`${name}_ms`, rounded(mean(some.map(({ shown }) => shown)))],
            [`${name}_timer_ms`, rounded(mean(some.map(({ timerWait }) => timerWait)))],
            [`${name}_worst_ms`, rounded(Math.max(...some.map(({ shown }) => shown)))],
            [`${name}_tries`, summarise(some.map(({ tries }) => tries)).median],
          ])),
          connect_ms: rounded(summarise(all.map(({ connect }) => connect)).median),
          after_ack_ms: rounded(summarise(all.map(({ afterAck }) => afterAck)).median),
        };
        write(options, {
          metric: "s108-live-reconnect", unit: "ms", samples, counts,
          clock: { start: "the port of the hub takes connections again", stop: "the first task after the frame in which a processor value pushed since then is on the screen", where: `${options.browser} headless, windows on the screen; one clock of one machine` },
          notes: [
            `samples: five pages with the random values ${JITTERS.join(", ")} lose the hub together, first for 5 s, then for 60 s; the METRIC is their mean, what a loss costs when it can end at any moment`,
            "a connection is refused at once while the hub is away; a network that only swallows packets is not measured",
            `a live value is sent when a page has its connection, then every ${PUSH_EVERY_MS} ms until the page shows one; the results of the checks are off`,
          ],
        });
        print("live_reconnect", [mean(samples)], counts);
      } finally {
        await Promise.all(visits.map(({ context }) => context.close()));
      }
    }
    return 0;
  } finally {
    await browser.close();
    await door.shut();
    await stopStack(stack);
  }
};
