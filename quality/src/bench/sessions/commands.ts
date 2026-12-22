// The sub-commands of the harness for the sessions: S11 (open session to the first frame) and S15 (a key to its echo, and a lot of output).
import type { Command } from "../command.ts";
import { terminalEcho } from "./echo.ts";
import { firstFrame } from "./first-frame.ts";

export const commands: Record<string, Command> = {
  "s11-session": firstFrame,
  "s15-terminal-echo": terminalEcho,
};
