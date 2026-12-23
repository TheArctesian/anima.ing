// S28: from the click on the tab Storage to the drives with the measured folders, then into the folders of the device.
import { createHash } from "node:crypto";
import type { Stack } from "../stack.ts";
import type { Answers } from "./answers.ts";
import { clicks, heaviestPath, tab, walkCommand, type Walk } from "./steps.ts";

const DRIVES = 12;
const DRIVE_BYTES = 16e12;
/** As many as a device measures. */
const MEASURED = 10;
/** One page of folders of the daemon (`PAGE` in crates/daemon-core/src/wire/batch/directory.rs). */
const FOLDERS = 48;

const idOf = (path: string): string => createHash("sha256").update(path).digest("hex");
const mountOf = (drive: number): string => (drive === 0 ? "/" : `/volume${drive}`);

const drives = Array.from({ length: DRIVES }, (_, at) => ({
  name: `sd${String.fromCharCode(97 + at)}`, kind: at < 2 ? "NVME" : "HDD", sizeBytes: DRIVE_BYTES, mounted: true,
  mounts: [{ path: mountOf(at), usedBytes: DRIVE_BYTES * (0.3 + at * 0.05), sizeBytes: DRIVE_BYTES, percent: 30 + at * 5 }],
  readBps: at * 1e6, writeBps: at * 5e5, busyPercent: at * 3,
}));

/** One level of folders below a path, in the order of the daemon. */
const foldersOf = (parent: string): { id: string; path: string }[] =>
  Array.from({ length: FOLDERS }, (_, at) => `${parent === "/" ? "" : parent}/folder-${String(at).padStart(2, "0")}`).map((path) => ({ id: idOf(path), path }));

function storageAnswers(): Answers {
  const known = new Map(foldersOf("/").map(({ id, path }) => [id, path]));
  const folders = foldersOf("/").slice(0, MEASURED).map((folder, at) => ({ ...folder, mount: "/", bytes: (at + 1) * 5e10 }));
  return {
    DeviceMetrics: async (_, real) => {
      const { device } = (await real()) as { device: { storage: object } };
      return { device: { ...device, storage: { ...device.storage, drives } } };
    },
    DeviceStorageReport: () => ({
      device: { storage: { folderIds: null, savedFolderIds: null, folderPaths: [], report: { sampledAt: new Date().toISOString(), dockerMount: "/", folders } } },
    }),
    BrowseStorageFolders: ({ parent }) => {
      const path = typeof parent === "string" ? (known.get(parent) ?? "/") : "/";
      return { device: { storageDirectory: { path, more: true, children: foldersOf(path) } } };
    },
  };
}

const PANEL = "#device-panel-storage";
const OPENS = `${PANEL} section[aria-label="Device folders"] button[aria-label^="Open "]`;
const lists = (first: string): string =>
  `() => { const found = document.querySelectorAll('${OPENS}'); return found.length === ${FOLDERS} && found[0].getAttribute('aria-label') === 'Open ${first}'; }`;

const storageWalk = (stack: Stack): Walk => ({
  metric: "s28-storage-tab",
  path: heaviestPath(stack),
  answers: storageAnswers(),
  steps: [
    {
      name: "storage_tab", act: clicks(tab("storage")), from: "clicked",
      shown: `() => document.querySelectorAll('${PANEL} .rows .drive').length === ${DRIVES} && document.querySelectorAll('${PANEL} .capacity tbody tr').length >= ${MEASURED}`,
    },
    {
      name: "folders_open", before: clicks(`${PANEL} button:has-text("Edit folders")`),
      act: clicks(`${PANEL} button:has-text("Browse folders")`), from: "clicked", shown: lists("/folder-00"),
    },
    { name: "folder_level", act: clicks(OPENS), from: "clicked", shown: lists("/folder-00/folder-00") },
  ],
  notes: [`${DRIVES} drives, ${MEASURED} measured folders and ${FOLDERS} folders a level, answered by the harness at once: the wait for a real device is not inside`],
});

export const s28StorageTab = walkCommand(18468, storageWalk);
