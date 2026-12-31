import { renameSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { REPO_ROOT } from "../repository.ts";
import { agentsFrom, COPY, copyText, RegistryError, SOURCE } from "./registry.ts";
import { readRegistry } from "./source.ts";

// A person starts this script and reads the difference before a commit (THR-351). No gate and no program runs it.
try {
  const agents = agentsFrom(await readRegistry(SOURCE));
  const path = join(REPO_ROOT, COPY);
  writeFileSync(`${path}.new`, copyText(agents, new Date().toISOString().slice(0, 10)));
  renameSync(`${path}.new`, path);
  console.log(`agents: wrote ${String(agents.length)} entries to ${COPY}; read the difference before you commit it`);
} catch (error) {
  if (!(error instanceof RegistryError)) throw error;
  for (const fault of error.faults) console.error(`agents: ${fault}`);
  console.error("agents: nothing was written");
  process.exit(1);
}
