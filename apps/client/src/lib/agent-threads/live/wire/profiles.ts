import type { Program } from '../../thread';

/** The account profiles of each program (R-784); a read that any caller may make. */
export interface ProfilesAction {
  readonly call: 'profiles';
}

/** One account profile: `usual` is the usual folder of the program, which has no `folder`. */
export interface Profile {
  readonly program: Program;
  readonly handle: string;
  readonly description: string | null;
  readonly folder: string | null;
  /** A start that names no profile uses this one. */
  readonly default: boolean;
}

export interface ProfilesOutcome {
  readonly outcome: 'profiles';
  readonly profiles: readonly Profile[];
}

const PROGRAMS: readonly string[] = ['claude_code', 'codex', 'grok', 'copilot', 'opencode'];
/** The runner keeps at most 6 named profiles and the usual folders of Claude Code and Codex (K8: 8 accounts). */
const MOST = 8;

function text(value: unknown): string | null {
  return typeof value === 'string' ? value : null;
}

function profileFrom(value: unknown): Profile | null {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) return null;
  const { program, handle, description, folder, default: chosen } = value as Record<string, unknown>;
  if (typeof program !== 'string' || !PROGRAMS.includes(program) || typeof handle !== 'string' || handle === '') return null;
  return { program: program as Program, handle, description: text(description), folder: text(folder), default: chosen === true };
}

/** The runner's list of profiles; a list with a row that does not parse is refused whole. */
export function profilesFrom(value: unknown): ProfilesOutcome | null {
  if (!Array.isArray(value) || value.length > MOST) return null;
  const profiles = value.map(profileFrom);
  return profiles.some((each) => each === null) ? null : { outcome: 'profiles', profiles: profiles as Profile[] };
}
