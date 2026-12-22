// The GraphQL operations that the heavy screens send, and the variables that each one gets from a real device of the fleet.
export interface Target {
  /** A device in the middle of the fleet that has checks. */
  deviceId: string;
  /** The check of that device with the shortest interval; a group has no beats. */
  checkId: string;
}
export interface Operation {
  /** The id of the metric: the document name, or the name and the variant. */
  id: string;
  screen: "layout" | "devices" | "device-detail" | "hosting" | "logs" | "map";
  /** The name of the document in `documents/documents.json` (the name of the client operation). */
  document: string;
  variables(target: Target): Record<string, unknown> | null;
  /** Follow `endCursor` of `devices` first, so that the timed request asks for the last page. */
  lastPage?: true;
  /** One sample is the walk over all pages of `devices`, one request after another, as a screen that needs the whole list does. */
  everyPage?: true;
}
/** First page of the Devices screen: the default query of the client (`devices/query.ts`: sort STATUS, first 200). */
export const DEVICES_VARIABLES = { sort: "STATUS", first: 200 };
const NONE = (): null => null;
const DEVICE = (target: Target) => ({ id: target.deviceId });
const DEVICE_ID = (target: Target) => ({ deviceId: target.deviceId });
export const OPERATIONS: Operation[] = [
  { id: "Me", screen: "layout", document: "Me", variables: NONE },
  { id: "Extensions", screen: "layout", document: "Extensions", variables: NONE },
  { id: "Devices", screen: "devices", document: "Devices", variables: () => DEVICES_VARIABLES },
  { id: "Tags", screen: "devices", document: "Tags", variables: NONE },
  { id: "Sites", screen: "devices", document: "Sites", variables: NONE },
  { id: "Device", screen: "device-detail", document: "Device", variables: DEVICE },
  { id: "DeviceChecks", screen: "device-detail", document: "DeviceChecks", variables: DEVICE_ID },
  { id: "DeviceMetrics.DAY", screen: "device-detail", document: "DeviceMetrics", variables: (target) => ({ id: target.deviceId, range: "DAY" }) },
  { id: "DeviceMetrics.WEEK", screen: "device-detail", document: "DeviceMetrics", variables: (target) => ({ id: target.deviceId, range: "WEEK" }) },
  { id: "Vpn", screen: "device-detail", document: "Vpn", variables: NONE },
  { id: "DeviceOsUpdateStatus", screen: "device-detail", document: "DeviceOsUpdateStatus", variables: DEVICE_ID },
  { id: "RunningWork", screen: "device-detail", document: "RunningWork", variables: () => ({ first: 20 }) },
  { id: "HostingMachines", screen: "hosting", document: "HostingMachines", variables: () => ({ diagnose: false }) },
  { id: "Containers", screen: "hosting", document: "Containers", variables: DEVICE_ID },
  { id: "Events", screen: "logs", document: "Events", variables: () => ({ first: 100 }) },
];
const BY_UPTIME = { sort: "UPTIME", first: 200 };
/** The history of a check asks for 100 beats (`HISTORY_PAGE`); a cursor is the time of the beat before the page, in microseconds. */
const HISTORY = (target: Target) => ({ id: target.checkId, first: 100 });
/** Six days back: older raw beats of the fleet are thinned, so a page there would span days that a real one does not. */
const SIX_DAYS_BACK = (): string => `h1.${(Date.now() - 6 * 86_400_000) * 1000}`;
const BY_NAME = { sort: "NAME", first: 50 };
/** Variants that run only when `--only` names them; the list above stays the one of the scorecard. */
export const VARIANTS: Operation[] = [
  { id: "Devices.UPTIME", screen: "devices", document: "Devices", variables: () => BY_UPTIME },
  { id: "Devices.UPTIME.last", screen: "devices", document: "Devices", variables: () => BY_UPTIME, lastPage: true },
  { id: "Devices.NAME", screen: "devices", document: "Devices", variables: () => BY_NAME },
  { id: "Devices.NAME.last", screen: "devices", document: "Devices", variables: () => BY_NAME, lastPage: true },
  { id: "HostingMachines.all", screen: "hosting", document: "HostingMachines", variables: () => ({ diagnose: false }), everyPage: true },
  { id: "CheckHeartbeats", screen: "device-detail", document: "CheckHeartbeats", variables: HISTORY },
  { id: "CheckHeartbeats.deep", screen: "device-detail", document: "CheckHeartbeats", variables: (target) => ({ ...HISTORY(target), after: SIX_DAYS_BACK() }) },
  { id: "ReadDeviceMap", screen: "map", document: "ReadDeviceMap", variables: NONE },
];
/** The operations of a run: the scorecard's, or those that `--only a,b` names (pure). */
export function chosen(only: string | undefined): Operation[] {
  if (only === undefined) return OPERATIONS;
  return only.split(",").map((id) => {
    const operation = [...OPERATIONS, ...VARIANTS].find((one) => one.id === id);
    if (operation === undefined) throw new Error(`bench: no operation named ${id}`);
    return operation;
  });
}
/** Documents that are not reads of a screen: the metrics subscription of the Devices screen and the rename of a device. */
export const SUBSCRIPTION_DOCUMENT = "CardReadingsAdded";
export const WRITE_DOCUMENT = "UpdateDevice";
export function documentNames(): string[] {
  return [...new Set([...[...OPERATIONS, ...VARIANTS].map((operation) => operation.document), SUBSCRIPTION_DOCUMENT, WRITE_DOCUMENT])];
}
