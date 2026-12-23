// The measuring harness of the run "faster and smaller": one sub-command for each metric.
import { commands as cli } from "./cli/commands.ts";
import { commands as client } from "./client/commands.ts";
import type { Command } from "./command.ts";
import { buildTime } from "./build-time.ts";
import { count } from "./count/count.ts";
import { commands as daemon } from "./daemon/commands.ts";
import { commands as database } from "./database/commands.ts";
import { fleet, fleetAdvance } from "./fleet.ts";
import { commands as gateway } from "./gateway/commands.ts";
import { commands as hub } from "./hub/commands.ts";
import { commands as sessions } from "./sessions/commands.ts";
import { sizes } from "./sizes.ts";
import { summary } from "./summary.ts";
import { REPO_ROOT } from "../repository.ts";

const COMMANDS: Record<string, Command> = { count, fleet, "fleet-advance": fleetAdvance, sizes, summary, "g5-build": buildTime, ...hub, ...database, ...client, ...cli, ...daemon, ...sessions, ...gateway };

const [name = "", ...args] = process.argv.slice(2);
const command = COMMANDS[name];
if (command === undefined) {
  console.error(`bench: give a sub-command: ${Object.keys(COMMANDS).join(", ")}`);
  process.exit(2);
}
process.exit(await command(REPO_ROOT, args));
