// @vitest-environment jsdom
import { flushSync } from 'svelte';
import { expect, it, vi } from 'vitest';
import { useScreen } from '$lib/code/screen.fixture';
import { LocalAgents, type LocalStanding } from '$lib/code/sign-in/local-agents.svelte';
import { MadeRunner } from '$lib/code/sign-in/runner.fixture';
import { fits, localRows } from '../list';
import OnThisComputer from './OnThisComputer.svelte';

vi.mock('motion', async (original) => (await import('$lib/code/screen.fixture')).fakeMotion(original));

const showScreen = useScreen();
const text = () => document.body.textContent.replaceAll(/\s+/g, ' ');
const buttons = () => [...document.querySelectorAll('button')].map((each) => each.textContent.trim());

async function show(program: 'copilot' | 'opencode', standing: LocalStanding) {
  const runner = new MadeRunner();
  runner.standing = standing;
  const local = new LocalAgents(runner.call);
  await local.load();
  showScreen(OnThisComputer, { local, program });
  await Promise.resolve();
  flushSync();
}

it('th263: a program that is not installed leads to Code tools, and has no sign-in yet', async () => {
  await show('copilot', 'missing');
  expect(text()).toContain('Install it in Code tools, then sign in here.');
  expect(buttons()).toEqual(['Open Code tools']);
});

it('th263: a program that is signed in says so, and offers a sign-in of a different account', async () => {
  await show('copilot', 'signed_in');
  expect(text()).toContain('GitHub Copilot can start threads on this computer.');
  expect(buttons()).toEqual(['Sign in again']);
  await show('opencode', 'signed_in');
  expect(text()).toContain('The free models of OpenCode stay off');
  expect(buttons()).toEqual(['Add another sign-in']);
});

it('th263: not signed in on this computer never needs attention', () => {
  const rows = localRows({ copilot: 'signed_out', opencode: 'missing' });
  expect(rows.map((row) => [row.name, row.line])).toEqual([
    ['GitHub Copilot', 'Not signed in on this computer'],
    ['OpenCode', 'Not installed on this computer'],
  ]);
  expect(rows.some((row) => fits(row, 'attention') || fits(row, 'connected'))).toBe(false);
  expect(fits(localRows({ copilot: 'signed_in', opencode: 'asking' })[0] ?? expect.fail('no row'), 'connected')).toBe(true);
});
