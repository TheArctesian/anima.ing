// S39: the Catalogue of Hosting with every entry that ships with the hub: its opening, a search, a recipe and its plan for a machine.
import type { Answers } from "../detail/answers.ts";
import { containersOf } from "../detail/containers.ts";
import { clicks, walkCommand, type Walk } from "../detail/steps.ts";
import type { Page } from "../engine.ts";
import { NOTE, ROW, hostingAnswers, sectionLink } from "./fleet.ts";

interface Planned {
  device: { ssh: object };
}

const answers = (): Answers => ({
  ...hostingAnswers(),
  CataloguePlanMachine: async (_, real) => {
    const { device } = (await real()) as unknown as Planned;
    return { device: { ...device, ssh: { enabled: true, credentialStored: true, hostKey: { algorithm: "ssh-ed25519" } } } };
  },
  CataloguePlanInventory: () => ({ containers: containersOf({ projects: 5, services: 7, alone: 15 }).map(({ name, ports }) => ({ name, ports })) }),
});

/** A page of Hosting that the hub answers alone: the start of the walks that need no container. */
export const ENTRY = ".catalogue .entries button.entry";
const FIND = '.catalogue .toolbar input[type="search"]';
/** The catalogue has more entries than this, and the search leaves fewer. */
const MANY = 20;
const entries = (condition: string): string => `() => { const found = document.querySelectorAll('${ENTRY}').length; return ${condition}; }`;

async function chooseMachine(page: Page): Promise<void> {
  const first = await page.evaluate<string>("document.querySelector('.preview select').options[1].value");
  await page.selectOption(".preview select", first);
}

const catalogueWalk = (): Walk => ({
  metric: "s39-hosting-catalogue",
  path: "/hosting",
  ready: ROW,
  answers: answers(),
  steps: [
    { name: "catalogue_open", act: clicks(sectionLink("/hosting/catalogue")), from: "clicked", shown: entries(`found > ${MANY}`) },
    { name: "catalogue_search", act: (page) => page.fill(FIND, "immich"), from: "typed", shown: entries(`found > 0 && found < ${MANY}`) },
    { name: "catalogue_clear", act: (page) => page.fill(FIND, ""), from: "typed", shown: entries(`found > ${MANY}`) },
    { name: "recipe_open", act: clicks(ENTRY), from: "clicked", shown: "() => document.querySelector('section.preview') !== null" },
    { name: "plan_read", before: chooseMachine, act: clicks('.preview button:has-text("Read plan")'), from: "clicked", shown: "() => document.querySelector('.preview .report') !== null" },
  ],
  notes: [NOTE, "the entries and the recipe come from the hub"],
});

export const s39HostingCatalogue = walkCommand(18479, catalogueWalk);
