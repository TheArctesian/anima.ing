import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { REPO_ROOT } from "../repository.ts";
import { agentsFrom, COPY, copyText, RegistryError, SOURCE } from "./registry.ts";

// A person starts this script and reads the difference before a commit (THR-351). No gate and no program runs it.
const LARGEST = 2_000_000;
const WAIT_MS = 30_000;

async function registry(): Promise<unknown> {
  const answer = await fetch(SOURCE, { redirect: "error", signal: AbortSignal.timeout(WAIT_MS) });
  if (!answer.ok) throw new RegistryError([`the registry answered ${String(answer.status)}`]);
  const bytes = await answer.arrayBuffer();
  if (bytes.byteLength > LARGEST) throw new RegistryError(["the registry is larger than expected"]);
  return JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes)) as unknown;
}

try {
  const agents = agentsFrom(await registry());
  writeFileSync(join(REPO_ROOT, COPY), copyText(agents, new Date().toISOString().slice(0, 10)));
  console.log(`agents: wrote ${String(agents.length)} entries to ${COPY}; read the difference before you commit it`);
} catch (error) {
  if (!(error instanceof RegistryError)) throw error;
  for (const fault of error.faults) console.error(`agents: ${fault}`);
  console.error("agents: nothing was written");
  process.exit(1);
}
