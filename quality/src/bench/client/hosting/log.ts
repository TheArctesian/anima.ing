// S38: the log of a container in the drawer below the full details of its application: its opening, 1,000 lines, a search, the largest log that the hub gives, and its scroll.
import type { Answers } from "../detail/answers.ts";
import { clicks, walkCommand, type Walk } from "../detail/steps.ts";
import type { Page } from "../engine.ts";
import { INSPECTOR, NOTE, ROW, hostingAnswers, prefixOf } from "./fleet.ts";

/** The first choice of the client, and the most lines that the hub reads. */
const FIRST_LINES = 200;
const MOST_LINES = 1000;
/** Of an ordinary line, and of a line of a log at the limit of 4 MiB for one answer. */
const LINE_BYTES = 180;
const LONG_LINE_BYTES = 4100;
/** A line with a word to search for comes once in this many. */
const MARKED_EVERY = 20;
const LEVELS = ["INFO", "INFO", "DEBUG", "WARN", "ERROR"];

function lineOf(at: number, bytes: number): { at: string; text: string } {
  const head = `${LEVELS[at % LEVELS.length]} [worker-${at % 8}] request ${at} ${at % MARKED_EVERY === 0 ? "timeout" : "done"} `;
  return { at: new Date(Date.UTC(2026, 11, 1) + at * 1000).toISOString(), text: head.padEnd(bytes, "path=/api/v1/objects status=200 bytes=5120 ") };
}

const project = `${prefixOf(0)}project-0`;
const service = (at: number): string => `${project}-service-${at}-1`;

/** Two containers of one project: the ordinary log, and the largest. */
function logAnswers(): Answers {
  const hosting = hostingAnswers();
  let largest: unknown;
  return {
    ...hosting,
    Containers: async (variables, real) => {
      const answer = (await hosting["Containers"]?.(variables, real)) as { containers: { id: string; name: string }[] };
      largest ??= answer.containers.find(({ name }) => name === service(1))?.id;
      return answer;
    },
    ContainerLog: ({ containerId, lines }) => ({
      containerLog: { cut: false, lines: Array.from({ length: Number(lines) }, (_, at) => lineOf(at, containerId === largest ? LONG_LINE_BYTES : LINE_BYTES)) },
    }),
  };
}

const DRAWER = ".workspace .drawer";
const LINE = `${DRAWER} ol.lines li`;
const lines = (count: number, also = "true"): string => `() => document.querySelectorAll('${LINE}').length === ${count} && ${also}`;
const read = (at: number): string => `${DRAWER} button:has-text("Read log for ${service(at)}")`;

async function openDrawer(page: Page): Promise<void> {
  await page.click(`${ROW} button[aria-label^="${project} on "]`);
  await page.click(`${INSPECTOR} button.full-link`);
  await page.click(`${DRAWER} > button`);
}

const logWalk = (): Walk => ({
  metric: "s38-container-log",
  path: "/hosting",
  ready: ROW,
  answers: logAnswers(),
  steps: [
    { name: "log_open", before: openDrawer, act: clicks(read(0)), from: "clicked", shown: lines(FIRST_LINES) },
    { name: "log_most_lines", act: clicks(`${DRAWER} [role="radiogroup"][aria-label="Lines"] [data-value="${MOST_LINES}"]`), from: "clicked", shown: lines(MOST_LINES) },
    { name: "log_search", act: (page) => page.fill(`${DRAWER} input[type="search"]`, "timeout"), from: "typed", shown: lines(MOST_LINES / MARKED_EVERY) },
    { name: "log_largest", act: clicks(read(1)), from: "clicked", shown: lines(MOST_LINES, `document.querySelector('${LINE} span').textContent.length === ${LONG_LINE_BYTES}`) },
  ],
  scrolled: LINE,
  notes: [NOTE, `lines of ${LINE_BYTES} bytes, and of ${LONG_LINE_BYTES} in the largest log; the live follow is not in a production build`],
});

export const s38ContainerLog = walkCommand(18478, logWalk);
