import { expect, it } from 'vitest';
import type { BotImportDraft } from '../api';
import { comesAcross, importInputs, nameClash, reviewRows } from './review';
import { IMPORT_SOURCES, linkProblem, MOST_FILE_BYTES, pickFiles, sourceOfLink } from './sources';

function nth<T>(list: readonly T[], index: number): T {
  const item = list[index];
  if (item === undefined) throw new Error(`no item ${String(index)}`);
  return item;
}

const claude = nth(IMPORT_SOURCES.filter((info) => info.source === 'CLAUDE_CODE_AGENT'), 0);
const copilot = nth(IMPORT_SOURCES.filter((info) => info.source === 'COPILOT_AGENT'), 0);

function aDraft(change: Partial<BotImportDraft> = {}): BotImportDraft {
  return { origin: '.claude/agents/triage.md', name: 'triage', program: 'claude_code', instructions: 'Label the new issues.', schedule: null, events: ['MENTION'], leftOut: ['model', 'mcpServers'], ...change };
}

const WHERE = { projectId: 'p1', repositoryId: 'r1', place: 'any', folder: '' };

it('THR-292: only the definition files of the source leave this computer; a file that can hold a secret never does', () => {
  const picked = pickFiles([
    { path: 'agents/triage.md', size: 900 },
    { path: 'agents/notes.txt', size: 10 },
    { path: 'agents/.env', size: 20 },
    { path: 'agents/.env.local.md', size: 20 },
    { path: 'node_modules/x/readme.md', size: 20 },
    { path: '.git/description.md', size: 20 },
    { path: 'agents/big.md', size: MOST_FILE_BYTES + 1 },
  ], claude);
  expect(picked).toEqual({ ok: true, paths: ['agents/triage.md'] });
  expect(pickFiles([{ path: 'agents/a.md', size: 1 }, { path: 'agents/b.agent.md', size: 1 }], copilot)).toEqual({ ok: true, paths: ['agents/b.agent.md'] });
});

it('TH224: a file that the hub never reads for a secret in its name never leaves this computer either', () => {
  const hermes = nth(IMPORT_SOURCES.filter((info) => info.source === 'HERMES'), 0);
  const picked = pickFiles([
    { path: 'profile/SOUL.md', size: 10 },
    { path: 'profile/cron/jobs.json', size: 10 },
    { path: 'profile/auth.json', size: 10 },
    { path: 'profile/Auth-copilot.json', size: 10 },
    { path: 'profile/github_token.json', size: 10 },
    { path: 'profile/credentials/openai.json', size: 10 },
    { path: 'profile/Sessions/2026-12-11.json', size: 10 },
    { path: 'profile/vault/notes.md', size: 10 },
    { path: 'profile/my-credential.md', size: 10 },
  ], hermes);
  expect(picked).toEqual({ ok: true, paths: ['profile/SOUL.md', 'profile/cron/jobs.json'] });
});

it('THR-292: a choice with no definition, too many files or too many bytes is refused before any file is read', () => {
  expect(pickFiles([{ path: 'a.txt', size: 1 }], claude)).toEqual({ ok: false, words: 'No .md file of Claude Code agents is in what you chose.' });
  const many = Array.from({ length: 201 }, (_, index) => ({ path: `agents/${String(index)}.md`, size: 1 }));
  expect(pickFiles(many, claude).ok).toBe(false);
  const heavy = Array.from({ length: 9 }, (_, index) => ({ path: `agents/${String(index)}.md`, size: MOST_FILE_BYTES }));
  expect(pickFiles(heavy, claude)).toEqual({ ok: false, words: 'The files hold more than 900 KiB in all: choose a smaller folder.' });
});

it('THR-292: a link is read only from GitHub, and its folder names its source', () => {
  expect(linkProblem('https://github.com/acme/web/tree/main/.claude/agents')).toBeNull();
  expect(linkProblem('https://example.com/acme/web/tree/main/.claude/agents')).not.toBeNull();
  expect(linkProblem('http://github.com/acme/web/tree/main/x')).not.toBeNull();
  expect(sourceOfLink('https://github.com/acme/web/tree/main/.github/workflows')).toBe('GITHUB_WORKFLOW');
  expect(sourceOfLink('https://github.com/acme/web/blob/main/bots/triage.json')).toBe('ANIMA');
  expect(sourceOfLink('https://github.com/acme/web/tree/main/prompts')).toBeNull();
});

it('THR-292: each chosen draft becomes the input of makeBot, with the repository and place of the review', () => {
  const rows = reviewRows([aDraft(), aDraft({ origin: '.claude/agents/release.md', name: 'release', events: [], schedule: { time: null, days: [], everyHours: 6, timeZone: 'UTC' } })]);
  nth(rows, 0).name = 'triager';
  nth(rows, 1).program = 'codex';
  const read = importInputs(rows, WHERE, new Set(), 'Europe/Berlin');
  expect(read).toEqual({ ok: true, inputs: [
    { origin: '.claude/agents/triage.md', input: { name: 'triager', program: 'claude_code', projectId: 'p1', repositoryId: 'r1', place: null, anyDevice: true, instructions: 'Label the new issues.', schedule: null, events: ['MENTION'], workers: 2 } },
    { origin: '.claude/agents/release.md', input: { name: 'release', program: 'codex', projectId: 'p1', repositoryId: 'r1', place: null, anyDevice: true, instructions: 'Label the new issues.', schedule: { everyHours: 6, timeZone: 'UTC' }, events: [], workers: 2 } },
  ] });
});

it('THR-292: a draft that is not chosen is not made', () => {
  const rows = reviewRows([aDraft(), aDraft({ origin: 'b.md', name: 'other' })]);
  nth(rows, 1).chosen = false;
  const read = importInputs(rows, WHERE, new Set(), 'UTC');
  expect(read.ok && read.inputs.map((each) => each.origin)).toEqual(['.claude/agents/triage.md']);
});

it('a clash of names, a missing repository and a draft with no trigger are said for each row, and nothing is made', () => {
  const rows = reviewRows([aDraft(), aDraft({ origin: 'b.md' }), aDraft({ origin: 'c.md', name: 'quiet', events: [] }), aDraft({ origin: 'd.md', name: 'kept' })]);
  expect(nameClash(nth(rows, 0), rows, new Set())).toBe('Another bot of this import has this name.');
  expect(nameClash(nth(rows, 3), rows, new Set(['kept']))).toBe('A bot of the hub has this name.');
  const read = importInputs(rows, { ...WHERE, repositoryId: '' }, new Set(['kept']), 'UTC');
  expect(read.ok).toBe(false);
  expect(read.ok ? [] : [...read.problems.keys()]).toEqual(['.claude/agents/triage.md', 'b.md', 'c.md', 'd.md']);
  expect(read.ok ? '' : read.problems.get('c.md')).toContain('repository: Choose a repository.');
  expect(read.ok ? '' : read.problems.get('c.md')).toContain('trigger: Give a schedule or an event of GitHub');
});

it('THR-292: the review says what comes across in words, and lists what stays behind by name only', () => {
  const row = nth(reviewRows([aDraft({ schedule: { time: '09:00', days: ['MONDAY'], everyHours: null, timeZone: 'UTC' }, events: ['MENTION', 'FAILED_WORKFLOW_RUN'] })]), 0);
  expect(comesAcross(row)).toEqual(['Name', 'What it does', 'Claude Code', 'Mon at 09:00 (UTC)', '@mentioned', 'CI fails']);
  expect(row.draft.leftOut).toEqual(['model', 'mcpServers']);
});
