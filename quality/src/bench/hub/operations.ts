// The GraphQL operations that the heavy screens send, and the variables that each one gets from a real device of the fleet.
import { COMPOSE_FILE, DOCKER_RUN } from "./compose-text.ts";

export interface Target {
  /** A device in the middle of the fleet that has checks. */
  deviceId: string;
  /** The check of that device with the shortest interval; a group has no beats. */
  checkId: string;
}
export interface Operation {
  /** The id of the metric: the document name, or the name and the variant. */
  id: string;
  screen: "layout" | "devices" | "device-detail" | "hosting" | "logs" | "map" | "audit" | "projects" | "command-line";
  /** The name of the document in `documents/documents.json` (the name of the client operation). */
  document: string;
  variables(target: Target): Record<string, unknown> | null;
  /** Follow `endCursor` of `devices` first, so that the timed request asks for the last page. */
  lastPage?: true;
  /** One sample is the walk over all pages of `devices`, one request after another, as a screen that needs the whole list does. */
  everyPage?: true;
  /** Text that the answer must hold, so that an operation on a seeded log cannot be timed on an empty one. */
  holds?: string;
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
/** The Logs screen opens on the last 24 hours and asks for the page and for the counts at the same time. */
const LAST_DAY = () => ({ filter: { since: new Date(Date.now() - 86_400_000).toISOString() }, first: 100 });
const DISK_FAILURE = () => ({ filter: { text: "disk failure" }, first: 100 });
const MORE = '"hasNextPage":true';
/** The cursor of a log is the time of the entry before the page, in microseconds, and its ID. */
const daysBack = (log: "e1" | "a1" | "d1", days: number): string => `${log}.${(Date.now() - days * 86_400_000) * 1000}.${"0".repeat(32)}`;
/** `anima timeline list` with no times asks for the day before now. */
const span = (days: number) => ({ from: new Date(Date.now() - days * 86_400_000).toISOString(), to: new Date().toISOString() });
/** The cursor of the session history is the same time as 8 bytes and the ID as 16, in base64url. */
function sessionsBefore(days: number): string {
  const bytes = Buffer.alloc(24);
  bytes.writeBigInt64BE(BigInt(Date.now() - days * 86_400_000) * 1000n);
  return `s1.${bytes.toString("base64url")}`;
}
/** The Projects screen asks for the first 50 of the kept projects and of the left out ones at the same time. */
const PROJECTS = (leftOut: boolean) => ({ leftOut, first: 50, after: null, browse: {} });
/** The cursor of a list of projects is the name of the project before the page, in hexadecimal, and its ID. */
const projectsAfter = (name: string): string => `p1.${Buffer.from(name).toString("hex")}.ffffffff-ffff-ffff-ffff-ffffffffffff`;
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
  { id: "Events.DAY", screen: "logs", document: "Events", variables: LAST_DAY, holds: MORE },
  { id: "Events.deep", screen: "logs", document: "Events", variables: () => ({ first: 100, after: daysBack("e1", 60) }), holds: MORE },
  { id: "Events.text", screen: "logs", document: "Events", variables: DISK_FAILURE, holds: "disk failure" },
  { id: "IntervalCounts.DAY", screen: "logs", document: "IntervalCounts", variables: () => ({ filter: LAST_DAY().filter }), holds: '"error":' },
  { id: "IntervalCounts.all", screen: "logs", document: "IntervalCounts", variables: NONE, holds: '"error":' },
  { id: "IntervalCounts.text", screen: "logs", document: "IntervalCounts", variables: () => ({ filter: DISK_FAILURE().filter }), holds: '"error":' },
  { id: "AuditList", screen: "audit", document: "AuditList", variables: () => ({ first: 100 }), holds: MORE },
  { id: "AuditList.deep", screen: "audit", document: "AuditList", variables: () => ({ first: 100, after: daysBack("a1", 300) }), holds: MORE },
  { id: "AuditChain", screen: "audit", document: "AuditChain", variables: NONE, holds: '"intact":true' },
  { id: "TimelineList", screen: "command-line", document: "TimelineList", variables: () => ({ ...span(1), first: 100 }), holds: MORE },
  { id: "TimelineList.max", screen: "command-line", document: "TimelineList", variables: () => ({ ...span(1), first: 200 }), holds: MORE },
  { id: "TimelineList.library", screen: "command-line", document: "TimelineList", variables: () => ({ ...span(88), categories: ["READING", "MEDIA"], first: 100 }), holds: '"source":"library"' },
  { id: "SessionList", screen: "command-line", document: "SessionList", variables: () => ({ first: 50 }), holds: MORE },
  { id: "SessionList.deep", screen: "command-line", document: "SessionList", variables: () => ({ first: 50, after: sessionsBefore(300) }), holds: MORE },
  { id: "DeviceSessions", screen: "device-detail", document: "DeviceSessions", variables: (target) => ({ ...DEVICE_ID(target), first: 50 }), holds: MORE },
  { id: "DeliveryList", screen: "command-line", document: "DeliveryList", variables: () => ({ first: 50 }), holds: MORE },
  { id: "DeliveryList.deep", screen: "command-line", document: "DeliveryList", variables: () => ({ first: 50, after: daysBack("d1", 25) }), holds: MORE },
  { id: "MaintenanceList", screen: "command-line", document: "MaintenanceList", variables: NONE, holds: "Window 200" },
  { id: "ContainerStorage", screen: "hosting", document: "ContainerStorage", variables: DEVICE_ID, holds: '"volumes":[{' },
  { id: "CatalogueEntries", screen: "hosting", document: "CatalogueEntries", variables: NONE, holds: '"composeFile":"' },
  { id: "HostingCheckCompose", screen: "hosting", document: "HostingCheckCompose", variables: () => ({ file: COMPOSE_FILE }), holds: '"syntaxValid":true,"problems":[],"cut":false' },
  { id: "HostingComposeFromRun", screen: "hosting", document: "HostingComposeFromRun", variables: () => ({ command: DOCKER_RUN }), holds: '"refusal":null' },
  { id: "Projects", screen: "projects", document: "Projects", variables: () => PROJECTS(false), holds: MORE },
  { id: "Projects.leftOut", screen: "projects", document: "Projects", variables: () => PROJECTS(true), holds: '"leftOut":true' },
  { id: "Projects.deep", screen: "projects", document: "Projects", variables: () => ({ ...PROJECTS(false), after: projectsAfter("bench-project-0400") }), holds: MORE },
  { id: "SharedProjectGroups", screen: "projects", document: "SharedProjectGroups", variables: NONE, holds: '"name":"Group 11"' },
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
