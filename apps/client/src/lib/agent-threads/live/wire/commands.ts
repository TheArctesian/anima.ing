interface TextCommand {
  readonly name: string;
  readonly description: string;
}

export interface ChosenSkill { readonly name: string; readonly path: string }

interface CatalogSkill extends ChosenSkill {
  readonly scope: 'repo' | 'system';
  readonly description: string;
}

export interface CommandsOutcome {
  readonly outcome: 'commands';
  readonly pending: boolean;
  readonly commands: readonly TextCommand[];
  readonly canCompact?: true;
  readonly skills?: readonly CatalogSkill[];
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

function validSkillPath(path: unknown): path is string {
  if (typeof path !== 'string' || path.length > 4096 || !path.startsWith('/') || !path.endsWith('/SKILL.md') || HIDDEN.test(path)) return false;
  return !path.slice(1).split('/').some((part) => part === '' || part === '.' || part === '..' || part.includes('\\'));
}

function skillFrom(value: unknown): CatalogSkill | null {
  if (typeof value !== 'object' || value === null) return null;
  const { name, path, scope, description, short } = value as Record<string, unknown>;
  if (typeof name !== 'string' || !COMMAND_NAME.test(name) || (scope !== 'repo' && scope !== 'system')) return null;
  if (!validSkillPath(path)) return null;
  const words = typeof short === 'string' ? short : description;
  return { name, path, scope, description: typeof words === 'string' && !HIDDEN.test(words) ? words.slice(0, MAX_DESCRIPTION) : '' };
}

export function scopedSkills(answer: CommandsOutcome, root: string): readonly CatalogSkill[] {
  const entries = (answer.skills ?? []).filter((skill) => skill.scope === 'system' || skill.path.startsWith(root + '/'));
  return entries.filter((skill) => !entries.some((other) =>
    other.name.toLowerCase() === skill.name.toLowerCase() && other.path !== skill.path,
  ));
}

function compactOffered(value: unknown): boolean {
  return typeof value === 'object' && value !== null &&
    'name' in value && value.name === 'compact' && 'run' in value && value.run === 'call' &&
    (!('leaves_computer' in value) || value.leaves_computer === false);
}

/** Read the command catalog and the one native call this UI knows how to invoke. */
export function commandsFrom(value: Record<string, unknown>): CommandsOutcome | null {
  if (typeof value.pending !== 'boolean' || !Array.isArray(value.commands)) return null;
  const rows: unknown[] = value.commands.slice(0, MAX_COMMANDS);
  const commands = rows.map(commandFrom).filter((command) => command !== null);
  const compact = rows.some(compactOffered);
  const skills = Array.isArray(value.skills) ? (value.skills as unknown[]).slice(0, MAX_COMMANDS).map(skillFrom).filter((skill) => skill !== null) : [];
  return { outcome: 'commands', pending: value.pending, commands, ...(compact ? { canCompact: true as const } : {}), ...(skills.length === 0 ? {} : { skills }) };
}
