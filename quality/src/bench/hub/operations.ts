// The GraphQL operations that the heavy screens send, and the variables that each one gets from a real device of the fleet.
export interface Target {
  /** A device in the middle of the fleet that has checks. */
  deviceId: string;
}
export interface Operation {
  /** The id of the metric: the document name, or the name and the variant. */
  id: string;
  screen: "layout" | "devices" | "device-detail" | "hosting" | "logs";
  /** The name of the document in `documents/documents.json` (the name of the client operation). */
  document: string;
  variables(target: Target): Record<string, unknown> | null;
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
  { id: "RunningWork", screen: "device-detail", document: "RunningWork", variables: () => ({ first: 50 }) },
  { id: "HostingMachines", screen: "hosting", document: "HostingMachines", variables: () => ({ diagnose: false }) },
  { id: "Containers", screen: "hosting", document: "Containers", variables: DEVICE_ID },
  { id: "Events", screen: "logs", document: "Events", variables: () => ({ first: 100 }) },
];
/** Documents that are not reads of a screen: the metrics subscription of the Devices screen and the rename of a device. */
export const SUBSCRIPTION_DOCUMENT = "CardReadingsAdded";
export const WRITE_DOCUMENT = "UpdateDevice";
export function documentNames(): string[] {
  return [...new Set([...OPERATIONS.map((operation) => operation.document), SUBSCRIPTION_DOCUMENT, WRITE_DOCUMENT])];
}
