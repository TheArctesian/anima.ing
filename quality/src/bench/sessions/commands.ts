// The sub-commands of the harness for the sessions: S11 (open session to the first frame), S15 (a key to its echo, and a lot of output)
// and S16 (a folder and a large file over the files tunnel).
import type { Command } from "../command.ts";
import { terminalEcho } from "./echo.ts";
import { filesTunnel } from "./files.ts";
import { firstFrame } from "./first-frame.ts";

export const commands: Record<string, Command> = {
  "s11-session": firstFrame,
  "s15-terminal-echo": terminalEcho,
  "s16-files": filesTunnel,
};
