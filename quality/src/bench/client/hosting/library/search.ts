// S45: the page Hugging Face of Hosting: its opening with 30 results, a search of 30 and of the most that the page offers, and the choice of a repository.
import type { Answers } from "../../detail/answers.ts";
import { clicks, walkCommand, type Walk } from "../../detail/steps.ts";
import type { Page } from "../../engine.ts";
import { ENTRY } from "../catalogue.ts";
import { INSPECTOR, sectionLink } from "../fleet.ts";

/** The first limit of the page, and its largest. */
const FIRST = 30;
const MOST = 50;

function repositoryOf(at: number, text: string): Record<string, unknown> {
  const approved = at % 3 > 0;
  const organisation = `${approved ? "approved" : "other"}-${at % 8}`;
  return {
    repository: `${organisation}/${text || "popular"}-${at}-GGUF`, organisation, approved, featured: at % 10 === 0, formats: at % 4 === 0 ? ["GGUF", "MLX"] : ["GGUF"],
    downloads: 9_000_000 - at * 150_000, likes: 6100 - at * 90, task: "text-generation", baseModel: `${organisation}/${text || "popular"}-${at}`, licence: "apache-2.0",
    createdAt: "2026-09-01T08:00:00Z",
  };
}

const searchAnswers = (): Answers => ({
  HostingModelHubSearch: ({ text, first }) => ({
    modelHubSearch: { repositories: Array.from({ length: Number(first) }, (_, at) => repositoryOf(at, String(text))), readAt: new Date().toISOString(), organisationsLeftOut: 2 },
  }),
});

const PANE = 'section[aria-label="Models on Hugging Face"]';
const NAME = `${PANE} li .name`;
const results = (count: number, text: string): string =>
  `() => { const names = [...document.querySelectorAll('${NAME}')]; return names.length === ${count} && names.every((name) => name.textContent.includes('${text}')); }`;

const asks = (text: string, first: number) => async (page: Page): Promise<void> => {
  await page.fill(`${PANE} input[aria-label="Search Hugging Face"]`, text);
  await page.fill(`${PANE} .filters input[type="number"]`, String(first));
};
const submit = clicks(`${PANE} form button[type="submit"]`);

const searchWalk = (): Walk => ({
  metric: "s45-model-search",
  path: "/hosting/catalogue",
  ready: ENTRY,
  answers: searchAnswers(),
  steps: [
    { name: "hugging_face_open", act: clicks(sectionLink("/hosting/hugging-face")), from: "clicked", shown: results(FIRST, "popular") },
    { name: "models_search", before: asks("qwen", FIRST), act: submit, from: "clicked", shown: results(FIRST, "qwen") },
    { name: "models_search_most", before: asks("llama", MOST), act: submit, from: "clicked", shown: results(MOST, "llama") },
    { name: "repository_open", act: clicks(`${PANE} li:has(.name) button`), from: "clicked", shown: `() => document.querySelector('${INSPECTOR} section[aria-label="Selected repository"]') !== null` },
  ],
  notes: ["the results are answered by the harness at once: Hugging Face and the hub's own read of it are not inside", `the page offers at most ${MOST} results`],
});

export const s45ModelSearch = walkCommand(18485, searchWalk);
