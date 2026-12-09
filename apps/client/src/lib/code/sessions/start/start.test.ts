import { expect, it } from 'vitest';
import type { StartTarget } from '../api';
import { startFolders, startInput, startNodes, startProjects } from './start';

const target: StartTarget = { device: 'dev-1', project: 'github.com/acme/web', folder: '/w/web', program: 'claude_code', expiresAt: '2026-12-08T09:00:00Z' };
const TARGETS: StartTarget[] = [target, { ...target, folder: '/w/web-2' }, { ...target, device: 'dev-2', program: 'codex', project: 'github.com/acme/api' }];

it('R-770: the start offers only what the nodes offered', () => {
  expect(startNodes(TARGETS, new Map([['dev-1', 'studio-mac'], ['dev-2', 'bazzite']]))).toEqual([{ id: 'dev-2', name: 'bazzite' }, { id: 'dev-1', name: 'studio-mac' }]);
  expect(startProjects(TARGETS, 'dev-1', 'claude_code')).toEqual(['github.com/acme/web']);
  expect(startProjects(TARGETS, 'dev-1', 'codex')).toEqual([]);
  expect(startFolders(TARGETS, 'dev-1', 'claude_code', 'github.com/acme/web')).toEqual(['/w/web', '/w/web-2']);
});

it('OD-THR149 A: a new session names its node and folder, keeps its launch ID, and never continues a session', () => {
  const read = startInput({ device: 'dev-1', program: 'claude_code', project: 'github.com/acme/web', folder: '/w/web', prompt: 'Read the README' }, 'launch-1');
  expect(read).toEqual({ ok: true, input: { launch: 'launch-1', device: 'dev-1', program: 'claude_code', project: 'github.com/acme/web', folder: '/w/web', prompt: 'Read the README', hubLoad: false } });
  expect(read.ok && 'continues' in read.input).toBe(false);
});

it('each missing choice says what to choose', () => {
  const draft = { device: '', program: 'codex' as const, project: '', folder: '', prompt: '' };
  expect(startInput(draft, 'l').ok).toBe(false);
  expect(startInput({ ...draft, device: 'dev-2', project: 'p', folder: 'f' }, 'l')).toEqual({ ok: false, words: 'Write the first prompt of the session.' });
});
