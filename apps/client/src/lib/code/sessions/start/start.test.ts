import { expect, it } from 'vitest';
import type { StartChoices, StartTarget } from '../api';
import { ANY, HUB, offeredProject, startedWords, startFolders, startInput, startNodes, startOffers, startProjects } from './start';

const target: StartTarget = { device: 'dev-1', project: 'github.com/acme/web', folder: '/w/web', program: 'claude_code', expiresAt: '2026-12-08T09:00:00Z' };
const TARGETS: StartTarget[] = [target, { ...target, folder: '/w/web-2' }, { ...target, device: 'dev-2', program: 'codex', project: 'github.com/acme/api' }];
const CHOICES: StartChoices = { targets: TARGETS, hubProjects: ['github.com/acme/api', 'github.com/acme/web'], projects: [], devices: [] };

it('R-770: the start offers only what the nodes offered', () => {
  expect(startNodes(TARGETS, new Map([['dev-1', 'studio-mac'], ['dev-2', 'bazzite']]))).toEqual([{ id: 'dev-2', name: 'bazzite' }, { id: 'dev-1', name: 'studio-mac' }]);
  expect(startProjects(CHOICES, 'dev-1', 'claude_code')).toEqual(['github.com/acme/web']);
  expect(startProjects(CHOICES, 'dev-1', 'codex')).toEqual([]);
  expect(startFolders(TARGETS, 'dev-1', 'claude_code', 'github.com/acme/web')).toEqual(['/w/web', '/w/web-2']);
});

it('OD-THR149 A: a new session names its node and folder, keeps its launch ID, and never continues a session', () => {
  const read = startInput({ device: 'dev-1', program: 'claude_code', project: 'github.com/acme/web', folder: '/w/web', prompt: 'Read the README', hubLoad: false }, 'launch-1');
  expect(read).toEqual({ ok: true, input: { launch: 'launch-1', device: 'dev-1', program: 'claude_code', project: 'github.com/acme/web', folder: '/w/web', prompt: 'Read the README', hubLoad: false } });
  expect(read.ok && 'continues' in read.input).toBe(false);
});

it('each missing choice says what to choose', () => {
  const draft = { device: '', program: 'codex' as const, project: '', folder: '', prompt: '', hubLoad: false };
  expect(startInput(draft, 'l').ok).toBe(false);
  expect(startInput({ ...draft, device: 'dev-2', project: 'p', folder: 'f' }, 'l')).toEqual({ ok: false, words: 'Write the first prompt of the session.' });
});

it('TH210: on the hub the start offers the projects of the hub and names no device and no folder', () => {
  expect(startProjects(CHOICES, HUB, 'codex')).toEqual(['github.com/acme/api', 'github.com/acme/web']);
  const read = startInput({ device: HUB, program: 'codex', project: 'github.com/acme/api', folder: '/w/web', prompt: 'Fix the build', hubLoad: true }, 'launch-2');
  expect(read).toEqual({ ok: true, input: { launch: 'launch-2', device: null, program: 'codex', project: 'github.com/acme/api', prompt: 'Fix the build', hubLoad: true } });
  expect(read.ok && 'folder' in read.input).toBe(false);
});

it('THR-290: a start on the hub waits until the person accepts the load of the hub', () => {
  const draft = { device: HUB, program: 'claude_code' as const, project: 'github.com/acme/web', folder: '', prompt: 'Read the README', hubLoad: false };
  expect(startInput(draft, 'l')).toEqual({ ok: false, words: 'Accept that the session uses the processor and the memory of the hub.' });
  expect(startInput({ ...draft, project: '' }, 'l')).toEqual({ ok: false, words: 'Choose a repository of the hub.' });
  expect(startInput({ ...draft, hubLoad: true }, 'l').ok).toBe(true);
});

it('THR-291: a start on any device sends anyDevice with no device and no folder, and needs the load of the hub accepted', () => {
  const draft = { device: ANY, program: 'claude_code' as const, project: 'github.com/acme/web', folder: '/w/web', prompt: 'Fix the build', hubLoad: false };
  expect(startInput(draft, 'l')).toEqual({ ok: false, words: 'Accept that the session uses the processor and the memory of the hub.' });
  const read = startInput({ ...draft, hubLoad: true }, 'launch-3');
  expect(read).toEqual({ ok: true, input: { launch: 'launch-3', device: null, anyDevice: true, program: 'claude_code', project: 'github.com/acme/web', prompt: 'Fix the build', hubLoad: true } });
  expect(startProjects(CHOICES, ANY, 'claude_code')).toEqual(['github.com/acme/api', 'github.com/acme/web']);
});

it('THR-293: a node in "Runs on" lists each folder it offered for the program with its repository, and the folder names the repository', () => {
  expect(startOffers(TARGETS, 'dev-1', 'claude_code')).toEqual([{ path: '/w/web', note: 'github.com/acme/web' }, { path: '/w/web-2', note: 'github.com/acme/web' }]);
  expect(startOffers(TARGETS, 'dev-1', 'codex')).toEqual([]);
  expect(offeredProject(TARGETS, 'dev-2', 'codex', '/w/web')).toBe('github.com/acme/api');
  expect(offeredProject(TARGETS, 'dev-2', 'claude_code', '/w/web')).toBe('');
});

it('the answer of the hub says where the session starts, or why it did not', () => {
  expect(startedWords('accepted', null, ANY)).toEqual({ done: true, words: 'The session starts on the machine that the hub picked. It shows in Code as a thread of that machine.' });
  expect(startedWords('refused', 'No machine can take this session now.', ANY)).toEqual({ done: false, words: 'The machine that the hub picked did not start it: No machine can take this session now..' });
  expect(startedWords('failed', null, HUB).words).toBe('The hub did not start it: failed.');
});
