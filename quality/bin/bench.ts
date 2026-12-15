// The measuring harness of the run "faster and smaller": one sub-command for each metric.
import { count } from "../src/bench/count.ts";
import { sizes } from "../src/bench/sizes.ts";
import { REPO_ROOT } from "../src/repository.ts";

const COMMANDS: Record<string, (root: string, args: string[]) => number | Promise<number>> = { count, sizes };

const [name = "", ...args] = process.argv.slice(2);
const command = COMMANDS[name];
if (command === undefined) {
  console.error(`bench: give a sub-command: ${Object.keys(COMMANDS).join(", ")}`);
  process.exit(2);
}
process.exit(await command(REPO_ROOT, args));
