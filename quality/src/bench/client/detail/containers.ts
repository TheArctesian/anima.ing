// S29: from the click on the tab Containers to the applications of a machine with 100 containers, and to the list of each container.
import { createHash } from "node:crypto";
import type { Stack } from "../stack.ts";
import { clicks, heaviestPath, tab, walkCommand, type Walk } from "./steps.ts";

function containerOf(name: string, project: string | null, at: number, service = 0): Record<string, unknown> {
  const stopped = at % 20 === 19;
  return {
    id: createHash("sha256").update(name).digest("hex"), actionsAvailable: true, managedApplicationId: null, name,
    image: `registry.example/${name}:1.${at}`, state: stopped ? "EXITED" : "RUNNING", status: stopped ? "Exited (1) 2 hours ago" : "Up 3 days (healthy)",
    health: stopped ? "NONE" : "HEALTHY", ports: [`0.0.0.0:${8000 + at}->80/tcp`, `[::]:${8000 + at}->80/tcp`], createdAt: "2026-11-18T08:00:00Z",
    composeProject: project, composeService: project === null ? null : `service-${service}`, composeWorkingDir: project === null ? null : `/srv/${project}`,
    composeFiles: project === null ? [] : [`/srv/${project}/compose.yaml`], composeProjectState: project === null ? null : "RUNNING",
    composeAdopted: project === null ? null : false, composeAdoptedWorkingDir: null, composeAdoptedFiles: [],
  };
}

export interface Shape {
  projects: number;
  services: number;
  /** Containers with no Compose project. */
  alone: number;
}

/** The containers of one machine; the prefix keeps the names of two machines apart. */
export function containersOf({ projects, services, alone }: Shape, prefix = ""): Record<string, unknown>[] {
  const composed = projects * services;
  return Array.from({ length: composed + alone }, (_, at) => {
    if (at >= composed) return containerOf(`${prefix}alone-${at - composed}`, null, at);
    const project = `${prefix}project-${Math.floor(at / services)}`;
    return containerOf(`${project}-service-${at % services}-1`, project, at, at % services);
  });
}

const SHAPE: Shape = { projects: 12, services: 7, alone: 16 };
const containers = containersOf(SHAPE);

const PANEL = "#device-panel-containers";
const rows = (count: number): string => `() => document.querySelectorAll('${PANEL} tr[id^="hosting-row-"]').length === ${count}`;

const containersWalk = (stack: Stack): Walk => ({
  metric: "s29-containers-tab",
  path: heaviestPath(stack),
  answers: { Containers: () => ({ containers }) },
  steps: [
    { name: "containers_tab", act: clicks(tab("containers")), from: "clicked", shown: rows(SHAPE.projects + SHAPE.alone) },
    { name: "containers_each", act: clicks(`${PANEL} [role="radiogroup"][aria-label="List"] [data-value="containers"]`), from: "clicked", shown: rows(containers.length) },
  ],
  notes: [`${containers.length} containers, answered by the harness at once: the hub's SSH connection and docker ps of a real machine are not inside`],
});

export const s29ContainersTab = walkCommand(18469, containersWalk);
