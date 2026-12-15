// The measuring harness of the run "faster and smaller": one sub-command for each metric.
import { commands as cli } from "../src/bench/cli/commands.ts";
import { commands as client } from "../src/bench/client/commands.ts";
import type { Command } from "../src/bench/command.ts";
import { buildTime } from "../src/bench/build-time.ts";
import { count } from "../src/bench/count.ts";
import { commands as daemon } from "../src/bench/daemon/commands.ts";
import { fleet, fleetAdvance } from "../src/bench/fleet.ts";
import { commands as hub } from "../src/bench/hub/commands.ts";
import { commands as sessions } from "../src/bench/sessions/commands.ts";
import { sizes } from "../src/bench/sizes.ts";
import { summary } from "../src/bench/summary.ts";
import { REPO_ROOT } from "../src/repository.ts";

const COMMANDS: Record<string, Command> = { count, fleet, "fleet-advance": fleetAdvance, sizes, summary, "g5-build": buildTime, ...hub, ...client, ...cli, ...daemon, ...sessions };

const [name = "", ...args] = process.argv.slice(2);
const command = COMMANDS[name];
if (command === undefined) {
  console.error(`bench: give a sub-command: ${Object.keys(COMMANDS).join(", ")}`);
  process.exit(2);
}
process.exit(await command(REPO_ROOT, args));
