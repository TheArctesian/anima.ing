// S40: the page Storage of Hosting with 500 volumes and 600 images on 20 machines: its opening, a search and the choice of a volume.
import { createHash } from "node:crypto";
import type { Answers } from "../detail/answers.ts";
import { clicks, walkCommand, type Walk } from "../detail/steps.ts";
import { INSPECTOR, MACHINES, NOTE, ROW, hostingAnswers, sectionLink } from "./fleet.ts";

const VOLUMES = 25;
const IMAGES = 30;
/** One volume in this many has no container. */
const UNUSED_EVERY = 5;

const sizeOf = (at: number): string => `${((at * 37) % 97) + 0.5}GB`;

const volumes = Array.from({ length: VOLUMES }, (_, at) => {
  const containers = at % UNUSED_EVERY === 0 ? [] : [`project-${at % UNUSED_EVERY}-service-${at}-1`];
  return { name: `volume-${String(at).padStart(2, "0")}`, driver: "local", size: sizeOf(at), containerCount: containers.length, containers };
});

const images = Array.from({ length: IMAGES }, (_, at) => ({
  id: `sha256:${createHash("sha256").update(`image-${at}`).digest("hex")}`, repository: `registry.example/image-${at}`, tag: `1.${at}`,
  size: sizeOf(at), sharedSize: "120MB", uniqueSize: sizeOf(at + 1), created: "3 weeks ago", containerCount: 1, containers: [`image-${at}-1`],
}));

const usage = [["Images", IMAGES], ["Containers", 50], ["Local Volumes", VOLUMES], ["Build Cache", 40]].map(([type, count]) => ({
  type, totalCount: count, activeCount: count, size: "412.5GB", reclaimable: "38.2GB (9%)",
}));

/** Every machine has the same volumes and images. */
export const storageAnswers = (): Answers => ({ ContainerStorage: () => ({ containerStorage: { images, volumes, usage } }) });

const RESOURCE = ".inventory th.volume";
const rows = (count: number, also = "true"): string => `() => document.querySelectorAll('${RESOURCE}').length === ${count} && ${also}`;

const storageWalk = (): Walk => ({
  metric: "s40-hosting-storage",
  path: "/hosting",
  ready: ROW,
  answers: { ...hostingAnswers(), ...storageAnswers() },
  steps: [
    {
      name: "storage_open", act: clicks(sectionLink("/hosting/storage")), from: "clicked",
      shown: rows(MACHINES * (VOLUMES + IMAGES), `document.querySelectorAll('[role="group"][aria-label^="Storage by size on "]').length === ${MACHINES}`),
    },
    { name: "storage_search", act: (page) => page.fill('.toolbar input[type="search"]', "volume-07"), from: "typed", shown: rows(MACHINES) },
    { name: "storage_choose", act: clicks(`${RESOURCE} button.inspect`), from: "clicked", shown: `() => document.querySelector('${INSPECTOR}') !== null` },
  ],
  notes: [NOTE, `${VOLUMES} volumes and ${IMAGES} images a machine, answered by the harness at once: docker system df of a real machine takes seconds and is not inside`],
});

export const s40HostingStorage = walkCommand(18480, storageWalk);
