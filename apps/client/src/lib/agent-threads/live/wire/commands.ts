interface TextCommand {
  readonly name: string;
  readonly description: string;
}

export interface CommandsOutcome {
  readonly outcome: 'commands';
  readonly pending: boolean;
  readonly commands: readonly TextCommand[];
}

const COMMAND_NAME = /^[A-Za-z0-9:_-]{1,64}$/u;
const HIDDEN = /[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]/u;
const MAX_DESCRIPTION = 200;
const MAX_COMMANDS = 200;

function commandFrom(value: unknown): TextCommand | null {
  if (typeof value !== 'object' || value === null) return null;
  const { name, description, run, leaves_computer: leavesComputer } = value as Record<string, unknown>;
  if (run !== 'text' || (leavesComputer !== undefined && leavesComputer !== false)) return null;
  if (typeof name !== 'string' || !COMMAND_NAME.test(name)) return null;
  const words = typeof description === 'string' && !HIDDEN.test(description) ? description.slice(0, MAX_DESCRIPTION) : '';
  return { name, description: words };
}

/** The plain text command subset from the runner. Calls and commands requiring confirmation stay off this path. */
export function commandsFrom(value: Record<string, unknown>): CommandsOutcome | null {
  if (typeof value.pending !== 'boolean' || !Array.isArray(value.commands)) return null;
  const commands = (value.commands as unknown[]).slice(0, MAX_COMMANDS).map(commandFrom).filter((command) => command !== null);
  return { outcome: 'commands', pending: value.pending, commands };
}
