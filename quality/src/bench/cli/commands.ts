// The sub-commands of the harness for the command line: S9 (own time of `anima`) and S10 (one MCP tool call).
import type { Command } from "../command.ts";
import { mcpCall } from "./mcp-call.ts";
import { ownTime } from "./own-time.ts";

export const commands: Record<string, Command> = {
  "s9-cli": ownTime,
  "s10-mcp": mcpCall,
};
