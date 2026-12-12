/**
 * The apps whose bots Code imports (THR-292; K1 `BotImportSource`), how the person gives their files, and which of the
 * chosen files go to the hub. Pure: a file comes in as its path and size; nothing here reads a file.
 */
import type { BotImportSource } from '$lib/hub/generated/graphql';

export interface SourceApp {
  readonly source: BotImportSource;
  readonly name: string;
  /** Where the definitions live, said to the person. */
  readonly where: string;
  /** A folder (its files are read) or single files. */
  readonly pick: 'folder' | 'files';
  /** The ends of the names of the files that hold definitions; only these leave this computer. */
  readonly ends: readonly string[];
  /** The hub can read it from a repository through its GitHub App in place of files. */
  readonly repository: boolean;
}

export const IMPORT_SOURCES: readonly SourceApp[] = [
  { source: 'CLAUDE_CODE_AGENT', name: 'Claude Code agents', where: '.claude/agents', pick: 'folder', ends: ['.md'], repository: true },
  { source: 'CODEX_AGENT', name: 'Codex agents', where: '.codex/agents', pick: 'folder', ends: ['.toml'], repository: true },
  { source: 'GITHUB_WORKFLOW', name: 'GitHub workflows', where: 'claude-code-action or codex-action', pick: 'folder', ends: ['.yml', '.yaml'], repository: true },
  { source: 'HERMES', name: 'Hermes Agent', where: 'A profile: SOUL.md and cron', pick: 'folder', ends: ['.md', '.json'], repository: false },
  { source: 'OPENCLAW', name: 'OpenClaw', where: 'A workspace: SOUL.md and cron', pick: 'folder', ends: ['.md', '.json'], repository: false },
  { source: 'ORCA', name: 'Orca', where: 'A bot package', pick: 'folder', ends: ['.json', '.md'], repository: false },
  { source: 'GROK_AGENT', name: 'Grok', where: '.grok/agents', pick: 'folder', ends: ['.md'], repository: true },
  { source: 'COPILOT_AGENT', name: 'GitHub Copilot', where: '.github/agents', pick: 'folder', ends: ['.agent.md'], repository: true },
  { source: 'OPENCODE_AGENT', name: 'OpenCode', where: '.opencode/agents', pick: 'folder', ends: ['.md'], repository: true },
  { source: 'ANIMA', name: 'Another Anima hub', where: 'An Anima bot file', pick: 'files', ends: ['.json'], repository: false },
];

/** The sources whose files name the program of a bot; the others give Claude Code, which the review offers to change. */
export const NAMES_PROGRAM: ReadonlySet<BotImportSource> = new Set(['CLAUDE_CODE_AGENT', 'CODEX_AGENT', 'GITHUB_WORKFLOW', 'ANIMA']);

/** The limits of K1 `BotImportFile`: at most 200 files, 256 KiB each and 900 KiB in all. */
export const MOST_FILES = 200;
export const MOST_FILE_BYTES = 256 * 1024;
export const MOST_BYTES = 900 * 1024;

export interface ChosenFile {
  readonly path: string;
  readonly size: number;
}

export type FilePick = { readonly ok: true; readonly paths: readonly string[] } | { readonly ok: false; readonly words: string };

/**
 * A folder that never holds a definition, and a file that can hold a secret: none of them leaves this computer. The
 * rule of a secret is the rule of the hub and of the `anima` command (`may_hold_a_secret`): `.env*`, `auth*.json`, a
 * name with `token` or `credential`, `*.pem`, `*.key`, and each file under `credentials/`, `sessions/` or `vault/`.
 * Hermes keeps its keys in `auth.json` beside `SOUL.md` (TH224, finding 3).
 */
const NEVER = /(^|\/)(\.git|node_modules)\//;
const SECRET_FOLDER = /(^|\/)(credentials|sessions|vault)\//i;
const SECRET = /(^|\/)(\.env[^/]*|auth[^/]*\.json|[^/]*(token|credential)[^/]*|[^/]*\.(pem|key))$/i;

function mayHoldASecret(path: string): boolean {
  return SECRET_FOLDER.test(path) || SECRET.test(path);
}

/**
 * The files of a chosen folder that go to the hub: those whose names end as the source's definitions do, never a file
 * that can hold a secret, and within the limits of K1. A file over 256 KiB is not a definition, so it stays here.
 */
export function pickFiles(files: readonly ChosenFile[], info: SourceApp): FilePick {
  const kept = files.filter((file) => !NEVER.test(file.path) && !mayHoldASecret(file.path) && info.ends.some((end) => file.path.toLowerCase().endsWith(end)) && file.size <= MOST_FILE_BYTES);
  if (kept.length === 0) return { ok: false, words: `No ${info.ends.join(' or ')} file of ${info.name} is in what you chose.` };
  if (kept.length > MOST_FILES) return { ok: false, words: `${String(kept.length)} files: choose a folder with at most ${String(MOST_FILES)}.` };
  const bytes = kept.reduce((sum, file) => sum + file.size, 0);
  if (bytes > MOST_BYTES) return { ok: false, words: 'The files hold more than 900 KiB in all: choose a smaller folder.' };
  return { ok: true, paths: kept.map((file) => file.path) };
}

const LINK = /^https:\/\/github\.com\/[^/\s]+\/[^/\s]+\/(blob|tree)\/[^/\s]+\/\S+$/;

/** A link of a file or folder of a repository on GitHub, the only link the hub reads (K1 `BotImportInput.link`). */
export function linkProblem(link: string): string | null {
  return LINK.test(link.trim()) ? null : 'Give a link of a file or folder on GitHub: https://github.com/owner/repo/tree/main/.claude/agents';
}

const LINK_SOURCES: readonly (readonly [RegExp, BotImportSource])[] = [
  [/\/\.claude\/agents(\/|$)/, 'CLAUDE_CODE_AGENT'],
  [/\/\.codex\/agents(\/|$)/, 'CODEX_AGENT'],
  [/\/\.github\/workflows(\/|$)/, 'GITHUB_WORKFLOW'],
  [/\/\.github\/agents(\/|$)/, 'COPILOT_AGENT'],
  [/\/\.grok\/agents(\/|$)/, 'GROK_AGENT'],
  [/\/\.opencode\/agents(\/|$)/, 'OPENCODE_AGENT'],
  [/\.json$/, 'ANIMA'],
];

/** The source that a link names by its folder; null when the person must say it. */
export function sourceOfLink(link: string): BotImportSource | null {
  const path = link.trim();
  return LINK_SOURCES.find(([pattern]) => pattern.test(path))?.[1] ?? null;
}
