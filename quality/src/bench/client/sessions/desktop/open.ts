// S64: from the click on VNC or RDP of a device in a full list to the first picture of its desktop: the first of the window, and one more after it.
import { clicked, onDesk, type Desk } from "../../code/desk.ts";
import { measured, type Waits } from "../../code/steps.ts";
import type { Page } from "../../engine.ts";
import { STALL_MS, until } from "../../watch.ts";
import { DEVICES, atList, withList } from "../list.ts";
import { SCREEN, serveDesktop } from "./screen.ts";

/** The page puts the display in its place once the first frame is drawn in it. */
export const PICTURE = "() => document.querySelector('[data-display] canvas') !== null && document.querySelector('[data-display]').getBoundingClientRect().width > 0";

async function openAndClose(page: Page, device: string): Promise<number> {
  const waited = await clicked(page, `button[aria-label="${device}"]`, PICTURE, { timeout: STALL_MS });
  await page.click('[role="tablist"] button[aria-label^="Close"]');
  await until(page, "document.querySelector('[data-display]') === null", STALL_MS);
  await atList(page, `button[aria-label="${device}"]`);
  return waited;
}

async function openOnce(desk: Desk): Promise<Waits> {
  const { context, page } = await withList(desk);
  try {
    await serveDesktop(page);
    await atList(page, 'button[aria-label="VNC to mac-mini"]');
    return { desktop_open: await openAndClose(page, "VNC to mac-mini"), desktop_open_again: await openAndClose(page, "VNC to mac-mini"), desktop_open_rdp: await openAndClose(page, "RDP to win-desktop") };
  } finally {
    await context.close();
  }
}

export const s64DesktopOpen = onDesk((desk) => measured(desk, "s64", openOnce, {
  notes: [
    `${DEVICES} devices; the first picture is a JPEG of ${SCREEN.width} by ${SCREEN.height}`,
    "the far end of the tunnel is in the page and draws at once: the hub, the gateway and the device are not inside",
  ],
}), openOnce);
