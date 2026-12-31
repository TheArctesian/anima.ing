import { expect, it } from 'vitest';
import type { SignInSource } from '../api';
import { sourceChoices } from './sources';

const NODES = new Map([['d-1', 'studio'], ['d-2', 'build-box'], ['d-3', 'old-mac']]);

function aSource(change: Partial<SignInSource> = {}): SignInSource {
  return { deviceId: 'd-1', program: 'codex', state: 'SIGNED_IN', copy: 'PERMITTED', reportedAt: '2026-12-09T10:00:00Z', ...change };
}

it('TH207: a permitted node with a sign-in can give a copy; the others are grey with the reason', () => {
  const choices = sourceChoices([
    aSource({ deviceId: 'd-1', copy: 'OFF' }),
    aSource({ deviceId: 'd-2' }),
    aSource({ deviceId: 'd-3', copy: 'UNSUPPORTED' }),
  ], 'codex', 'Codex', NODES);
  expect(choices.map((choice) => [choice.node, choice.enabled])).toEqual([['build-box', true], ['old-mac', false], ['studio', false]]);
  expect(choices[0]?.reason).toBeNull();
  expect(choices[2]).toMatchObject({ reason: 'It does not permit a copy. Run this command there:', command: 'anima-daemon sign-ins allow codex' });
  expect(choices[1]?.reason).toContain('system service');
});

it('TH207: Claude Code that a node cannot give names the Keychain; a signed-out node says so', () => {
  const [mac] = sourceChoices([aSource({ program: 'claude_code', copy: 'UNSUPPORTED' })], 'claude_code', 'Claude Code', NODES);
  expect(mac?.reason).toContain('Keychain');
  const [out] = sourceChoices([aSource({ state: 'SIGNED_OUT' })], 'codex', 'Codex', NODES);
  expect(out).toMatchObject({ enabled: false, reason: 'Not signed in to Codex. Sign in there first.', command: null });
});

it('TH207: only the program of the bot is offered, and a state the node cannot read still permits a try', () => {
  const choices = sourceChoices([aSource({ program: 'claude_code' }), aSource({ state: 'UNKNOWN' })], 'codex', 'Codex', NODES);
  expect(choices).toEqual([{ device: 'd-1', node: 'studio', enabled: true, reason: null, command: null }]);
});
