// S29: from the click on the tab Containers to the applications of a machine with 100 containers, and to the list of each container.
import { createHash } from "node:crypto";
import type { Stack } from "../stack.ts";
import { clicks, heaviest, tab, walkCommand, type Walk } from "./steps.ts";

const PROJECTS = 12;
const SERVICES = 7;
const ALONE = 16;

function containerOf(name: string, project: string | null, at: number): Record<string, unknown> {
  const stopped = at % 20 === 19;
  return {
    id: createHash("sha256").update(name).digest("hex"), actionsAvailable: true, managedApplicationId: null, name,
    image: `registry.example/${name}:1.${at}`, state: stopped ? "EXITED" : "RUNNING", status: stopped ? "Exited (1) 2 hours ago" : "Up 3 days (healthy)",
    health: stopped ? "NONE" : "HEALTHY", ports: [`0.0.0.0:${8000 + at}->80/tcp`, `[::]:${8000 + at}->80/tcp`], createdAt: "2026-11-18T08:00:00Z",
    composeProject: project, composeService: project === null ? null : `service-${at % SERVICES}`, composeWorkingDir: project === null ? null : `/srv/${project}`,
    composeFiles: project === null ? [] : [`/srv/${project}/compose.yaml`], composeProjectState: project === null ? null : "RUNNING",
    composeAdopted: project === null ? null : false, composeAdoptedWorkingDir: null, composeAdoptedFiles: [],
  };
}

/** Twelve Compose projects of seven services, and sixteen containers with no project. */
const containers = [
  ...Array.from({ length: PROJECTS * SERVICES }, (_, at) => containerOf(`project-${Math.floor(at / SERVICES)}-service-${at % SERVICES}-1`, `project-${Math.floor(at / SERVICES)}`, at)),
  ...Array.from({ length: ALONE }, (_, at) => containerOf(`alone-${at}`, null, PROJECTS * SERVICES + at)),
];

const PANEL = "#device-panel-containers";
const rows = (count: number): string => `() => document.querySelectorAll('${PANEL} tr[id^="hosting-row-"]').length === ${count}`;

const containersWalk = (stack: Stack): Walk => ({
  metric: "s29-containers-tab",
  device: heaviest(stack),
  answers: { Containers: () => ({ containers }) },
  steps: [
    { name: "containers_tab", act: clicks(tab("containers")), from: "clicked", shown: rows(PROJECTS + ALONE) },
    { name: "containers_each", act: clicks(`${PANEL} [role="radiogroup"][aria-label="List"] [data-value="containers"]`), from: "clicked", shown: rows(containers.length) },
  ],
  notes: [`${containers.length} containers, answered by the harness at once: the hub's SSH connection and docker ps of a real machine are not inside`],
});

export const s29ContainersTab = walkCommand(18469, containersWalk);
