// What the runner says of the worktree of a thread: generated, near its limits, the same at each run (pure).

export interface ChangedFile {
  path: string;
  kind: "modified";
  additions: number;
  deletions: number;
  binary: false;
  patch: string;
  /** The rows that the page draws for the patch. */
  rows: number;
}

const FILES = 50;
/** The runner leaves a patch of more than 1,500 lines out. */
const LARGE_HUNKS = 48;
const SMALL_HUNKS = 2;
const HUNK_LINES = 30;

/** Three hunk lines in ten are removed or added, as in an edit of a function. */
function hunkOf(at: number): { lines: string[]; additions: number; deletions: number } {
  const lines: string[] = [];
  for (let line = 0; line < HUNK_LINES; line++) {
    const sign = line % 10 === 4 ? "-" : line % 10 === 5 || line % 10 === 6 ? "+" : " ";
    lines.push(`${sign}    let row_${line} = store.read(${at}, ${line}).await?;`);
  }
  const [additions, deletions] = ["+", "-"].map((sign) => lines.filter((line) => line.startsWith(sign)).length) as [number, number];
  const start = at * 60 + 1;
  return { lines: [`@@ -${start},${HUNK_LINES - additions} +${start},${HUNK_LINES - deletions} @@ impl Store`, ...lines], additions, deletions };
}

function fileOf(at: number): ChangedFile {
  const path = `crates/hub/src/area_${at % 8}/module_${at}.rs`;
  const hunks = Array.from({ length: at === 0 ? LARGE_HUNKS : SMALL_HUNKS }, (_, hunk) => hunkOf(hunk));
  const body = hunks.flatMap((hunk) => hunk.lines);
  const sum = (of: "additions" | "deletions"): number => hunks.reduce((all, hunk) => all + hunk[of], 0);
  const head = [`diff --git a/${path} b/${path}`, "index 1111111..2222222 100644", `--- a/${path}`, `+++ b/${path}`];
  return { path, kind: "modified", additions: sum("additions"), deletions: sum("deletions"), binary: false, patch: `${[...head, ...body].join("\n")}\n`, rows: body.length };
}

export interface Changes {
  files: [ChangedFile, ChangedFile, ...ChangedFile[]];
  additions: number;
  deletions: number;
  truncated: false;
}

/** The uncommitted changes of a worktree; the first file is the large one. */
export function changesOf(): Changes {
  const files = Array.from({ length: FILES }, (_, at) => fileOf(at)) as Changes["files"];
  return { files, additions: files.reduce((all, file) => all + file.additions, 0), deletions: files.reduce((all, file) => all + file.deletions, 0), truncated: false };
}

/** The top folder of a project: 200 names, the most that the page asks for. */
export const FOLDER = Array.from({ length: 200 }, (_, at) => (at < 40 ? { path: `folder-${at}`, folder: true } : { path: `module-${at}.rs`, folder: false }));

const PREVIEW_LINES = 2000;
const PREVIEW_CHARS = 65_536;

/** The text of a file that the runner cut at 2,000 lines and the page takes at most 65,536 characters of. */
export const PREVIEW = Array.from({ length: PREVIEW_LINES }, (_, at) => `    let n${at} = read(${at});`.padEnd(Math.floor(PREVIEW_CHARS / PREVIEW_LINES) - 1, " ")).join("\n");
