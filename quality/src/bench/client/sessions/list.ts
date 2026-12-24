// The full list of devices from which a session opens.
import { sit, type Desk, type Seat } from "../code/desk.ts";
import { worldOf } from "../code/world.ts";
import type { Page } from "../engine.ts";
import { DEVICE_ROW, linkSelector } from "../screens.ts";
import { STALL_MS, until } from "../watch.ts";

export const DEVICES = 1000;
/** The first page of the list. */
export const ROWS = 200;

export const withList = (desk: Desk, script?: string): Promise<Seat> => sit(desk, worldOf([]), { devices: DEVICES, ...(script === undefined ? {} : { script }) });

/** The list with the button that connects to a device. */
export async function atList(page: Page, connect: string): Promise<void> {
  await page.click(linkSelector("/devices"));
  await until(page, `document.querySelectorAll('${DEVICE_ROW}').length >= ${ROWS} && document.querySelector('${connect}')`, STALL_MS);
  await page.waitForLoadState("networkidle");
}
