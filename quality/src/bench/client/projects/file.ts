// S72: the files of a repository: from the click on Code to its root folder, and from the click on a source file of 10,000 lines to its text.
import { clicked, onDesk, type Desk } from "../code/desk.ts";
import { measured, type Waits } from "../code/steps.ts";
import type { Answers } from "../detail/answers.ts";
import { STALL_MS, until } from "../watch.ts";
import { NOTE, openProjects, withProjects } from "./open.ts";

const OPTIONS = { timeout: STALL_MS };
export const LINES = 10_000;
/** GitHub gives the text of a file up to 1 MB; a larger one is not shown. */
export const TEXT_LIMIT = 1_000_000;
const ENTRIES = 40;
const NAME = "store.rs";
const SHAPES = [
  "impl DeviceStore {",
  "    /// The rows of one device, in the order of the names.",
  "    pub async fn rows(&self, device: DeviceId) -> Result<Vec<Row>, StoreError> {",
  "        sqlx::query_as(ROWS).bind(device).fetch_all(&self.pool).await.map_err(StoreError::from)",
  "    }",
  "",
];

/** Rust as a generator would write it, each line with its number, so that no two are the same. */
export const sourceText = (): string =>
  Array.from({ length: LINES }, (_, at) => { const line = SHAPES[at % SHAPES.length] ?? ""; return line === "" ? "" : `${line} // ${at + 1}`; }).join("\n");

function fileAnswers(): Answers {
  const text = sourceText();
  const read = { at: new Date().toISOString(), stale: false, problem: null };
  const entries = Array.from({ length: ENTRIES }, (_, at) => {
    const kind = at < 10 ? "DIRECTORY" : "FILE";
    const name = at === 10 ? NAME : kind === "FILE" ? `part-${at}.rs` : `folder-${at}`;
    return { name, path: name, kind, size: kind === "FILE" ? text.length : 0 };
  });
  return {
    ForgeCodeDirectory: ({ ref, path }) => ({ codeDirectory: { ref, path, entries, partial: false, read } }),
    ForgeCodeFile: ({ path }) => ({ codeFile: { path, name: path, size: text.length, content: "TEXT", text, url: `https://github.com/acme/web/blob/main/${String(path)}` } }),
  };
}

const ENTRY = 'ul[aria-label="Files"] > li';

async function readOnce(desk: Desk): Promise<Waits> {
  const { context, page } = await withProjects(desk, { answers: fileAnswers() });
  try {
    await openProjects(page);
    await page.waitForLoadState("networkidle");
    await page.click(".projects li.entry .name a");
    await until(page, "document.querySelector('ol[aria-label=\"Commits\"] > li.row')", STALL_MS);
    await page.waitForLoadState("networkidle");
    const folder = await clicked(page, '[role="tab"]:has-text("Code")', `() => document.querySelectorAll('${ENTRY}').length === ${ENTRIES}`, OPTIONS);
    await page.waitForLoadState("networkidle");
    const file = await clicked(page, `${ENTRY} button:text-is("${NAME}")`, `() => document.querySelectorAll('ol[aria-label="Text of ${NAME}"] > li').length === ${LINES}`, OPTIONS);
    return { code_file: file, code_folder: folder };
  } finally {
    await context.close();
  }
}

export const s72ProjectFile = onDesk((desk) => measured(desk, "s72", readOnce, {
  notes: [`a file of ${LINES} lines and ${sourceText().length} characters, in a folder of ${ENTRIES} entries`, NOTE],
}), readOnce);
