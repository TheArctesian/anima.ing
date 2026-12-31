// S67: five live sessions over the full list of devices: from the click on a tab of the strip to its session, and from the click on Devices back to the list.
import { clicked, onDesk, type Desk } from "../code/desk.ts";
import { measured, type Waits } from "../code/steps.ts";
import type { Page } from "../engine.ts";
import { TOGGLE } from "../devices/atlas/show.ts";
import { linkSelector } from "../screens.ts";
import { STALL_MS, until } from "../watch.ts";
import { serveDesktop } from "./desktop/screen.ts";
import { DEVICES, ROWS, atList, withList } from "./list.ts";
import { logOf } from "./shell/shell.ts";
import { serveInPage } from "./tunnel.ts";

const OPTIONS = { timeout: STALL_MS };
/** The one device of the fixtures with SSH: each click opens one more session. */
const SHELLS = Array.from({ length: 3 }, () => 'button[aria-label="SSH to gpu-box"]');
const DESKTOPS = ['button[aria-label="VNC to mac-mini"]', 'button[aria-label="RDP to win-desktop"]'];
const SESSIONS = SHELLS.length + DESKTOPS.length;
/** Output of a shell that is longer than its screen. */
const LOG_BYTES = 64 * 1024;

/** A shell that prints its whole log once the page told it its size. */
const shellOf = (bytes: number): string => `(peer) => {
  let open = false;
  peer.heard = (data) => {
    if (open || typeof data !== 'string' || JSON.parse(data).type !== 'resize') return;
    open = true;
    peer.say(new TextEncoder().encode(${JSON.stringify(logOf(bytes))}).buffer);
  };
}`;

const PANELS = '.panes > [role="tabpanel"]';
const tabAt = (at: number): string => `[role="tablist"] [data-slot]:nth-child(${at + 1}) [role="tab"]`;
/** The panel of that tab is the one that shows, with its canvas in its place. */
const paneShows = (at: number): string =>
  `() => { const panel = document.querySelectorAll('${PANELS}')[${at}]; return panel?.hidden === false && panel.querySelector('canvas')?.getBoundingClientRect().width > 0; }`;
const LIST_SHOWS = "() => document.querySelector('.pages.covered') === null && document.querySelector('.panes').hidden";

/** The far ends of the sessions of a page whose list has the map: its canvas lies over the strip of tabs, so no click would reach a tab from the list. */
export async function serveSessions(page: Page, logBytes: number): Promise<void> {
  await atList(page, SHELLS[0] ?? "");
  await page.click(TOGGLE);
  await until(page, "document.querySelector('.atlas') === null", STALL_MS);
  await serveInPage(page, "/terminal", shellOf(logBytes));
  await serveDesktop(page);
}

/** One session after the other, each with the button that connects to it. */
export async function openSessions(page: Page, connects: string[]): Promise<void> {
  for (const [at, connect] of connects.entries()) {
    await atList(page, connect);
    await page.click(connect);
    await until(page, `(${paneShows(at)})()`, STALL_MS);
    // The glide of the new tab and the first output.
    await Bun.sleep(800);
  }
}

async function switchOnce(desk: Desk): Promise<Waits> {
  const { context, page } = await withList(desk);
  const show = (at: number): Promise<number> => clicked(page, tabAt(at), paneShows(at), OPTIONS);
  try {
    await serveSessions(page, LOG_BYTES);
    await openSessions(page, [...SHELLS, ...DESKTOPS]);
    const waits = { toTab: [] as number[], toList: [] as number[], fromList: [] as number[] };
    for (let at = 0; at < SESSIONS; at++) {
      waits.toTab.push(await show(at));
      await Bun.sleep(300);
      waits.toList.push(await clicked(page, linkSelector("/devices"), LIST_SHOWS, OPTIONS));
      await Bun.sleep(300);
      waits.fromList.push(await show(at));
      await Bun.sleep(300);
    }
    if (!(await page.evaluate<boolean>(`document.querySelectorAll('${PANELS}').length === ${SESSIONS}`))) throw new Error("bench: a session ended before the last switch");
    return { session_tab: waits.toTab, session_to_list: waits.toList, session_from_list: waits.fromList };
  } finally {
    await context.close();
  }
}

export const s67SessionTabs = onDesk((desk) => measured(desk, "s67", switchOnce, {
  notes: [
    `${SHELLS.length} SSH sessions with a screen full of output and ${DESKTOPS.length} desktops, over ${ROWS} rows of ${DEVICES} devices, with the map off`,
    "the content of a session is in a canvas that stays; the wait ends with the first task after the frame that shows its panel",
  ],
}), switchOnce);
