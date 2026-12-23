// S35, S36: the page Hosting with 20 machines of 50 containers: its opening, and each change of its list; the other pages of Hosting use the same machines.
import type { Answers } from "../detail/answers.ts";
import { containersOf, type Shape } from "../detail/containers.ts";
import { clicks, walkCommand, type Walk } from "../detail/steps.ts";
import type { Page } from "../engine.ts";
import { START_SCREEN, linkSelector } from "../screens.ts";

export const MACHINES = 20;
const SHAPE: Shape = { projects: 5, services: 7, alone: 15 };
export const APPLICATIONS = MACHINES * (SHAPE.projects + SHAPE.alone);
const CONTAINERS = MACHINES * (SHAPE.projects * SHAPE.services + SHAPE.alone);

interface Machines {
  devices: { pageInfo: object; edges: { node: { id: string; ssh: object } }[] };
}

/** The prefix of each name on a machine. */
export const prefixOf = (machine: number): string => `m${String(machine).padStart(2, "0")}-`;

/** SSH as the hub gives it for a machine that is ready for Docker; a read without `$diagnose` has only the first field. */
const readySsh = (ssh: object): object => ({ ...ssh, enabled: true, ...("credentialStored" in ssh ? { credentialStored: true, hostKey: { __typename: "HostKey" } } : {}) });

/**
 * The first machines of the hub's own list, all with SSH, and the containers of each. With `everyDevice` the list keeps all its
 * pages and the devices after those machines have no SSH.
 */
export function hostingAnswers(everyDevice = false): Answers {
  const known = new Map<unknown, Record<string, unknown>[]>();
  return {
    HostingMachines: async ({ after }, real) => {
      const { devices } = (await real()) as unknown as Machines;
      const hosts = typeof after === "string" ? 0 : MACHINES;
      const edges = devices.edges.map(({ node }, at) => ({ node: { ...node, ssh: at < hosts ? readySsh(node.ssh) : { ...node.ssh, enabled: false } } }));
      edges.slice(0, hosts).forEach(({ node }, at) => known.set(node.id, containersOf(SHAPE, prefixOf(at))));
      if (everyDevice) return { devices: { ...devices, edges } };
      return { devices: { ...devices, pageInfo: { ...devices.pageInfo, hasNextPage: false }, edges: edges.slice(0, hosts) } };
    },
    Containers: ({ deviceId }) => ({ containers: known.get(deviceId) ?? [] }),
  };
}

export const NOTE = `${MACHINES} machines with ${CONTAINERS} containers, answered by the harness at once: the hub's SSH connections and docker ps of real machines are not inside`;
export const ROW = 'tr.summary[id^="hosting-row-"]';
const rows = (count: number, also = "true"): string =>
  `() => { const rows = [...document.querySelectorAll('${ROW}')]; return rows.length === ${count} && ${also}; }`;

/** The inspector of a list of Hosting at the width of the harness, which is also the width of a new window of the application. */
export const INSPECTOR = "[data-hosting-sheet]";

/** The link of a page of Hosting in the bar beside its pages. */
export const sectionLink = (path: string): string => `nav[aria-label="Hosting sections"] ${linkSelector(path)}`;

const openWalk = (): Walk => ({
  metric: "s35-hosting-open",
  path: START_SCREEN,
  ready: linkSelector("/hosting"),
  answers: hostingAnswers(),
  steps: [{ name: "hosting_open", act: clicks(linkSelector("/hosting")), from: "clicked", shown: rows(APPLICATIONS) }],
  notes: [NOTE],
});

const FIND = '.toolbar input[type="search"]';
const types = (text: string) => (page: Page): Promise<void> => page.fill(FIND, text);
const chooseState = async (page: Page): Promise<void> => {
  await page.selectOption('.toolbar label.choice:has-text("Sort") select', "state");
};

const filterWalk = (): Walk => ({
  metric: "s36-hosting-filter",
  path: "/hosting",
  ready: ROW,
  answers: hostingAnswers(),
  steps: [
    { name: "hosting_search", act: types("project-3"), from: "typed", shown: rows(MACHINES) },
    { name: "hosting_sort", before: types(""), act: chooseState, from: "typed", shown: rows(APPLICATIONS, "rows[0].querySelector('.state.up') === null") },
    {
      name: "hosting_expand", act: clicks(`${ROW} button[aria-label^="${prefixOf(0)}project-0 on "]`), from: "clicked",
      shown: `() => document.querySelectorAll('table[aria-label^="Details for ${prefixOf(0)}project-0 on "] tr.inner td.action').length === ${SHAPE.services}`,
    },
    { name: "containers_view", before: (page) => page.keyboard.press("Escape"), act: clicks('[role="radiogroup"][aria-label="List"] [data-value="containers"]'), from: "clicked", shown: rows(CONTAINERS) },
    { name: "containers_search", act: types("service-4"), from: "typed", shown: rows(MACHINES * SHAPE.projects) },
    { name: "containers_clear", act: types(""), from: "typed", shown: rows(CONTAINERS) },
  ],
  notes: [NOTE],
});

export const s35HostingOpen = walkCommand(18475, openWalk);
export const s36HostingFilter = walkCommand(18476, filterWalk);
