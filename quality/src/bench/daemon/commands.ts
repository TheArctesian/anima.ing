// The sub-commands of the harness for the daemon: S12 (the daemon at rest).
import type { Command } from "../command.ts";
import { daemonRest } from "./rest.ts";

export const commands: Record<string, Command> = {
  "s12-daemon-rest": daemonRest,
};
