// S46: the model copies of Hosting while 8 of 200 download: their opening, a search, a copy, and one read that the page makes by itself (`--seed models`).
import type { Answers } from "../../detail/answers.ts";
import { clicks, walkCommand, type Walk } from "../../detail/steps.ts";
import type { Page } from "../../engine.ts";
import { STALL_MS, until } from "../../watch.ts";
import { ENTRY } from "../catalogue.ts";
import { INSPECTOR, sectionLink } from "../fleet.ts";

const COPIES = 200;
const DOWNLOADS = 8;
const TOTAL_BYTES = 8_000_000_000;

interface Listed {
  modelCopies: Record<string, unknown>[];
}

/** The hub's copies, of which the first ones download: each read finds them further on, and one of them waits at every second read. */
function copyAnswers(): Answers {
  let reads = 0;
  return {
    HostingModelCopies: async (_, real) => {
      const { modelCopies } = (await real()) as unknown as Listed;
      const read = ++reads;
      const bytes = 1_000_000_000 + (read % 500) * 12_000_000;
      const progress = { bytes, totalBytes: TOTAL_BYTES, bytesPerSecond: 2_400_000, secondsLeft: Math.round((TOTAL_BYTES - bytes) / 2_400_000) };
      return {
        modelCopies: modelCopies.map((copy, at) => {
          if (at >= DOWNLOADS) return copy;
          return at === 0 && read % 2 === 0 ? { ...copy, state: "QUEUED", progress: null, reason: null, load: null } : { ...copy, state: "DOWNLOADING", progress, reason: null, load: null };
        }),
      };
    },
  };
}

const ROW = ".copies button.address";
const rows = (condition: string): string => `() => { const found = document.querySelectorAll('${ROW}').length; return ${condition}; }`;
const FIND = '.page input[type="search"]';
const types = (text: string) => (page: Page): Promise<void> => page.fill(FIND, text);

const DOWNLOADING = "document.querySelectorAll('.copies progress').length";

/** Right after one read of the page, so that the next one is five seconds away. */
async function afterRead(page: Page): Promise<void> {
  await page.keyboard.press("Escape");
  await page.evaluate(`window.__downloading = ${DOWNLOADING}`);
  await until(page, `${DOWNLOADING} !== window.__downloading`, STALL_MS);
  await page.evaluate(`window.__downloading = ${DOWNLOADING}`);
}

const copiesWalk = (): Walk => ({
  metric: "s46-model-copies",
  path: "/hosting/catalogue",
  ready: ENTRY,
  answers: copyAnswers(),
  steps: [
    { name: "copies_open", act: clicks(sectionLink("/hosting/models")), from: "clicked", shown: rows(`found === ${COPIES}`) },
    { name: "copies_search", act: types("model-07"), from: "typed", shown: rows(`found > 0 && found < ${COPIES}`) },
    { name: "copy_open", before: types(""), act: clicks(ROW), from: "clicked", shown: `() => document.querySelector('${INSPECTOR} .review') !== null` },
    { name: "copies_read_again", before: afterRead, act: () => Promise.resolve(), from: "answered", shown: `() => ${DOWNLOADING} !== window.__downloading` },
  ],
  notes: [`${COPIES} copies and 200 found models of the hub's own database; the harness turns ${DOWNLOADS} copies into downloads`],
});

export const s46ModelCopies = walkCommand(18486, copiesWalk);
