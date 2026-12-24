// The screens that the client metrics open: the path, the link of the navigation, and the selector that shows real content.

export interface Screen {
  path: string;
  /** The screen where the tap is made: `/settings` sends little. */
  from: string;
  /** What a person taps to open it: its link in the navigation (`lib/nav/nav.ts`). */
  tap: string;
  /** Present when the screen shows data from the hub, not its frame or its skeleton. */
  content: string;
}

/** `tbody tr th.c-name a[data-device-id]` is a device of the table view (`DeviceTable.svelte:92`); the status badge also has the attribute. */
export const DEVICE_ROW = "tbody tr th.c-name a[data-device-id]";

/** A device of the phone layout (`PhoneRows.svelte`), and the last part of its "Needs you" (`NeedsYou.svelte`). */
export const PHONE_ROW = ".phone-devices a[data-device-id]";
export const PHONE_ATTENTION = ".results details.history";

/** An event of the page Logs, and the same with the counts of the hub above it (`Timeline.svelte` names its bars "Loaded events by time" until then). */
export const LOG_ROW = '.work ol[aria-label="Log events"] li.row';
export const LOG_TIMELINE = `.bars[aria-label="Events by time"] ~ ${LOG_ROW}`;

/** An extension of the page Extensions, once the list of the hub is there. */
export const EXTENSION_ROW = 'ul.rows[aria-busy="false"] > li.extension';

/** Where a tap on a navigation link starts: a screen that sends little (`/settings`). */
export const START_SCREEN = "/settings";

export const SCREENS: Record<string, Screen> = {
  devices: { path: "/devices", from: START_SCREEN, tap: linkSelector("/devices"), content: DEVICE_ROW },
  /** `tr.group` is the header of a machine in the list (`HostingList.svelte:55`); the fleet has no containers, so no `hosting-row-` row exists. */
  hosting: { path: "/hosting", from: START_SCREEN, tap: linkSelector("/hosting"), content: "tr.group" },
};

/** The detail of a device shows real data when its first tab panel has finished loading (`TabPanel.svelte:28`). */
export const DETAIL_CONTENT = '[role="tabpanel"][aria-busy="false"]';
/** The lines of the first chart of the Overview (`ResourceHistory.svelte`), which has a request of its own. */
export const DETAIL_CHARTS = ".history svg.lines polyline";

export function linkSelector(href: string): string {
  return `a[href="${href}"]`;
}
