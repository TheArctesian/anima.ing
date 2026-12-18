// The version gates (U9; ROL-034, ROL-037, ROL-069, ROL-070, FND-016; R-897): the previous
// release and this tree on one throwaway PostgreSQL 17 (R-009). Run it through
// quality/bin/with-postgres.ts. It prints no password, key, token or enrolment code (LOG-007).
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { clusterOf, installRoles, ROOT } from "../versions/database.ts";
import { summary, WAITING, type Verdict } from "../versions/gates.ts";
import { endProcessesOf, stopEach } from "../versions/processes.ts";
import { candidatePrograms, findPrevious, previousPrograms } from "../versions/programs.ts";
import { candidateVersion } from "../versions/release.ts";
import { backup, restoreCopy, restoreDump, type TakenDump } from "../versions/restore.ts";
import { rolling } from "../versions/rolling.ts";

/** The programs of a release stay here between runs; on GitHub the workflow rust-cache fills it. */
const CACHE = process.env["ANIMA_VERSIONS_CACHE"] || join(ROOT, "target", "versions");

function annotate(text: string, waiting: boolean): void {
  if (process.env["GITHUB_ACTIONS"] !== "true") return;
  console.log(`::${waiting ? "warning" : "error"} title=version gates::${text.replaceAll("\n", " ")}`);
}

async function main(): Promise<number> {
  const cluster = clusterOf(process.env["DATABASE_URL"], process.env["PATH"] ?? "");
  const release = await findPrevious(ROOT);
  console.log(`versions: the previous release is ${release.tag} (${release.commit}): the newest hub tag that is not this commit`);
  const previous = await previousPrograms(ROOT, release, CACHE);
  const candidate = await candidatePrograms(ROOT, candidateVersion(release.version));
  // A short folder: a socket path holds at most 103 bytes. /tmp is sticky, which the daemon accepts.
  const folder = mkdtempSync(join(tmpdir(), "anima-versions-"));
  const verdicts: Verdict[] = [];
  try {
    const passwords = await installRoles(cluster, join(folder, "roles"));
    const gate = {
      cluster,
      passwords,
      previous,
      candidate,
      folder,
      report: (check: Verdict["check"], failure?: string) => {
        verdicts.push(failure === undefined ? { check } : { check, failure });
        console.log(`versions: ${failure === undefined ? "pass" : "fail"} ${check.id}`);
      },
    };
    let taken: TakenDump = { failure: "the previous release did not serve, so it made no dump" };
    await rolling(gate, async (database) => {
      taken = await backup(gate, database);
    });
    await restoreDump(gate, taken);
    await restoreCopy(gate);
  } finally {
    await stopEach();
    endProcessesOf(folder);
    if (process.env["ANIMA_VERSIONS_KEEP"] === "1") console.log(`versions: the folder of the run stays at ${folder}`);
    else rmSync(folder, { recursive: true, force: true });
  }
  const result = summary(verdicts);
  for (const line of result.lines) {
    console.log(line);
    if (line.startsWith("FAIL")) annotate(line, line.startsWith("FAIL, NOT REQUIRED"));
  }
  console.log("versions: not covered: the update messages of K8 Section 8, which no hub or daemon sends before U6 (docs/research/updates/u9-gates.md)");
  if (WAITING.size > 0) console.log(`versions: ${WAITING.size} check waits for the operator and does not fail the gate: ${[...WAITING.keys()].join(", ")}`);
  return result.exitCode;
}

try {
  // `--previous` names the commit of the previous release only: the key of its cache in gates.yml.
  if (process.argv[2] === "--previous") {
    console.log((await findPrevious(ROOT)).commit);
    process.exit(0);
  }
  // `--build-previous` fills the cache only: the workflow rust-cache saves it under main.
  if (process.argv[2] === "--build-previous") {
    const previous = await previousPrograms(ROOT, await findPrevious(ROOT), CACHE);
    console.log(`versions: the programs of ${previous.version} are in ${previous.folder}`);
    process.exit(0);
  }
  process.exit(await main());
} catch (error) {
  const text = `version gates (ROL-034, ROL-037, FND-016): the gate could not run: ${error instanceof Error ? error.message : String(error)}`;
  console.error(text);
  annotate(text, false);
  process.exit(1);
}
