// S44: the model library of Hosting with 50 models of 4 variants and the fit of each on every machine: its opening, a search, a model and a longer context (`--seed models`).
import { clicks, walkCommand, type Walk } from "../../detail/steps.ts";
import type { Page } from "../../engine.ts";
import { ENTRY } from "../catalogue.ts";
import { INSPECTOR, sectionLink } from "../fleet.ts";

const MODELS = 50;
const LIST = 'section[aria-label="The models of the library"]';
const ROW = `${LIST} li > button`;
const rows = (condition: string): string => `() => { const found = document.querySelectorAll('${ROW}').length; return ${condition}; }`;
const types = (text: string) => (page: Page): Promise<void> => page.fill(`${LIST} input[type="search"]`, text);

const MACHINES = `${INSPECTOR} ul.machines li`;
const CONTEXT = `${INSPECTOR} [role="radiogroup"][aria-label="Context"]`;

/** An attribute once the first machine has a new estimate, because the watch does not see a text that changes. */
const WATCH_FITS = `(() => {
  const estimate = () => document.querySelector('${MACHINES}')?.textContent;
  const before = estimate();
  new MutationObserver(() => { if (estimate() !== before) document.documentElement.setAttribute('data-bench-fits', 'new'); })
    .observe(document.querySelector('${INSPECTOR}'), { characterData: true, childList: true, subtree: true });
})()`;

const libraryWalk = (): Walk => ({
  metric: "s44-model-library",
  path: "/hosting/catalogue",
  ready: ENTRY,
  steps: [
    { name: "library_open", act: clicks(sectionLink("/hosting/library")), from: "clicked", shown: rows(`found >= ${MODELS}`) },
    { name: "library_search", act: types("model-07"), from: "typed", shown: rows("found === 1") },
    { name: "model_open", before: types(""), act: clicks(ROW), from: "clicked", shown: `() => document.querySelectorAll('${MACHINES}').length > 0` },
    {
      name: "context_choose", from: "clicked",
      before: async (page) => { await page.evaluate(WATCH_FITS); },
      act: clicks(`${CONTEXT} [data-value="32768"]`),
      shown: "() => document.documentElement.hasAttribute('data-bench-fits')",
    },
  ],
  notes: ["the hub's own library and fits: one read of the fits for each model"],
});

export const s44ModelLibrary = walkCommand(18484, libraryWalk);
