// S60: Code on another node: from the click to the 20 workspaces of the first node, then from the choice of another node to its own.
import type { Page } from "../../engine.ts";
import { linkSelector } from "../../screens.ts";
import { STALL_MS, armWhen, painted, until } from "../../watch.ts";
import { clicked, deviceId, onDesk, sit, type Desk } from "../desk.ts";
import { measured, type Waits } from "../steps.ts";
import { worldOf } from "../world.ts";

const world = worldOf([]);
const NODES = 20;
const WORKSPACES = 20;

/** The workspace of a node: the first eight letters, which the page shows, are its own. */
const workspaceOf = (device: string, at: number): string => `${device.slice(-4)}${at.toString(16).padStart(4, "0")}-0000-7000-8000-000000000001`;

const coded = (device: string, at: number): Record<string, unknown> => ({ workspace: workspaceOf(device, at), generation: 1, enabled: true, ready: true, listeningPorts: [3000, 5173], session: null });

const managed = (device: string, at: number): Record<string, unknown> => ({
  workspace: workspaceOf(device, at),
  request: `0190e000-0000-7000-8000-${at.toString(16).padStart(12, "0")}`,
  state: "completed",
  action: { kind: "start", generation: 1, memory_bytes: 2 ** 31, cpu_millis: 2000, tasks: 256 },
  receipt: { result: { workspace: workspaceOf(device, at), generation: 1, phase: "running", storageBytes: 2 ** 33 } },
});

const listed = <T>(row: (at: number) => T): T[] => Array.from({ length: WORKSPACES }, (_, at) => row(at));

const answers = {
  CodeNodeWorkspaces: ({ device }: Record<string, unknown>) => ({ managedCodeWorkspaces: listed((at) => coded(String(device), at)) }),
  CodeWorkspaceInventory: ({ device }: Record<string, unknown>) => ({
    managedNodeWorkspaces: { device, available: true, capacity: { storageBytes: 2 ** 35, memoryBytes: 2 ** 33, cpuMillis: 8000, tasks: 512 }, workspaces: listed((at) => managed(String(device), at)) },
  }),
  CodeNodePreviews: () => ({ managedCodePreviews: [] }),
};

const PICKER = '.node-picker > label:first-of-type select';
/** Both lists of the workspaces of the node: the one to work in and the one to manage. */
const shows = (device: string): string =>
  `() => [...document.querySelectorAll('.node-picker select')].filter((list) => [...list.options].filter((option) => option.value.startsWith('${device.slice(-4)}')).length === ${WORKSPACES}).length === 2`;

/** From the change event of the list of nodes. */
async function chosen(page: Page, device: string): Promise<number> {
  await armWhen(page, shows(device));
  await page.evaluate("document.addEventListener('change', (event) => { window.__chosen = event.timeStamp; }, { capture: true, once: true })");
  await page.selectOption(PICKER, device);
  const { shown } = await painted(page, STALL_MS);
  return shown - (await page.evaluate<number>("window.__chosen"));
}

async function openOnce(desk: Desk): Promise<Waits> {
  const { context, page } = await sit(desk, world, { devices: NODES, answers });
  try {
    await page.click(linkSelector("/code"));
    await until(page, "document.querySelector('button[aria-label=\"Code on a node\"]')", STALL_MS);
    await page.waitForLoadState("networkidle");
    const first = await clicked(page, 'button[aria-label="Code on a node"]', "() => [...document.querySelectorAll('.node-picker select')].filter((list) => list.options.length >= 20).length === 3", { timeout: STALL_MS });
    return { nodes_open: first, nodes_other: [await chosen(page, deviceId(3)), await chosen(page, deviceId(4))] };
  } finally {
    await context.close();
  }
}

export const s60CodeNodes = onDesk((desk) => measured(desk, "s60", openOnce, {
  notes: [
    `${NODES} generated nodes and those of the fixtures, ${WORKSPACES} workspaces each, all running`,
    "each request passes through the harness, which answers at once: the hub is not inside",
  ],
  clock: { start: "the click event, or the change event of the list of nodes", stop: "the first task after the frame with both lists of the workspaces of the node" },
}), openOnce);
