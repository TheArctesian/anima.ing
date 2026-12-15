// The sub-commands of the harness for the sessions: S11 (open session to the first frame).
import type { Command } from "../command.ts";
import { firstFrame } from "./first-frame.ts";

export const commands: Record<string, Command> = {
  "s11-session": firstFrame,
};
