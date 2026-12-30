// S82: the page Sign in of a browser: from the start of the page to a form that takes the name, and from the last digit of the code to the first device.
import { clicked, onDesk, signedOut, type Desk } from "../code/desk.ts";
import { measured, type Waits } from "../code/steps.ts";
import type { Page } from "../engine.ts";
import { recorded } from "../frames.ts";
import { DEVICE_ROW } from "../screens.ts";
import { summarise } from "../../samples.ts";
import { STALL_MS, Stalled, painted, until } from "../watch.ts";

const CONTINUE = "[data-sign-in] form > button[type=submit]:enabled";
/** A page of the list. */
const DEVICES = 200;
/** How long the doors behind the form are watched. */
const DOORS_MS = 2000;
/** The sign-in loads a new document: the time of the last key goes over in the storage of the tab. */
const KEEP_KEY = `document.addEventListener('keydown', (event) => sessionStorage.setItem('bench-key', String(performance.timeOrigin + event.timeStamp)), true);`;

/** From the last key in the document before to the first task after the frame with the first device. */
async function arrived(page: Page): Promise<number> {
  const deadline = performance.now() + STALL_MS;
  while (performance.now() < deadline) {
    // An evaluation fails while the new document takes the place of the old one: the next look decides.
    const wait = await page.evaluate<number | null>("location.pathname === '/devices' && window.__bench.shown !== null ? performance.timeOrigin + window.__bench.shown - Number(sessionStorage.getItem('bench-key')) : null").catch(() => null);
    if (wait !== null) return wait;
    await Bun.sleep(5);
  }
  throw new Stalled("bench: no device after the sign-in");
}

async function signInOnce(desk: Desk): Promise<Waits> {
  const { username, password, code } = desk.stage.operator;
  const { context, page } = await signedOut(desk, DEVICES, `${CONTINUE}, ${DEVICE_ROW}`, KEEP_KEY);
  try {
    await page.goto(`${desk.stage.origin}/sign-in`, { waitUntil: "commit" });
    const { shown: form } = await painted(page, STALL_MS);
    await page.waitForLoadState("networkidle");
    const doors = await recorded(page, DOORS_MS, async (stop) => {
      while (!stop()) await Bun.sleep(50);
      return {};
    });
    await page.fill("#username", username);
    await page.fill("#password", password);
    const step = await clicked(page, CONTINUE, `() => document.activeElement?.getAttribute('aria-label') === 'Digit 1 of 6'`, { timeout: STALL_MS });
    for (const [at, digit] of [...code].entries()) {
      await until(page, `document.activeElement?.getAttribute('aria-label') === 'Digit ${at + 1} of 6'`, STALL_MS);
      await page.keyboard.press(digit);
    }
    const devices = await arrived(page);
    const rows = await page.evaluate<number>(`document.querySelectorAll('${DEVICE_ROW}').length`);
    if (rows < DEVICES) throw new Error(`bench: ${rows} devices after the sign-in`);
    return { sign_in: devices, sign_in_form: form, sign_in_step: step, sign_in_doors_p95: summarise(doors.log.deltas).p95 };
  } finally {
    await context.close();
  }
}

export const s82SignIn = onDesk((desk) => measured(desk, "s82", signInOnce, {
  notes: [
    `a browser with an empty cache; sign_in is the last digit to the first of ${DEVICES} devices, in a new document; sign_in_form is the start of the navigation to a button that can be pressed`,
    "sign_in_step is Continue to the boxes of the code; sign_in_doors_p95 is the gap between two animation frames while the form waits",
    "the synthetic hub checks no password hash: the time of the real check is a metric of the hub",
  ],
  clock: { start: "the last key, the navigation or the click", stop: "the first task after the frame with the content" },
}), signInOnce);
