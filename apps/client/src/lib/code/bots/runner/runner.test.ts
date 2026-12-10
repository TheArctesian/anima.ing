import { expect, it } from 'vitest';
import type { HubRunner } from '../api';
import { programWords, runnerWords, sizeWords } from './runner';

function aRunner(change: Partial<HubRunner> = {}): HubRunner {
  return { state: 'READY', version: '0.9.0', slots: 2, activeRuns: 0, memoryMib: 8192, processors: 4, seenAt: null, egress: 'RESTRICTED', programs: [], ...change };
}

it('R-772: only a ready runner takes runs; each other state says what to do', () => {
  expect(runnerWords(aRunner()).ready).toBe(true);
  for (const state of ['NOT_INSTALLED', 'DOWN', 'VERSION_MISMATCH', 'EGRESS_OPEN', 'TOO_SMALL'] as const) {
    const words = runnerWords(aRunner({ state }));
    expect(words.ready).toBe(false);
    expect(words.detail).not.toBeNull();
  }
  expect(runnerWords(aRunner({ state: 'EGRESS_OPEN' })).title).toContain('route out is open');
  expect(runnerWords(aRunner({ state: 'TOO_SMALL' })).detail).toContain('Choose a node');
});

it('R-772: a ready runner that cannot test its route out says the firewall step is pending', () => {
  expect(runnerWords(aRunner({ egress: 'UNKNOWN' })).detail).toContain('firewall step');
});

it('THR-290: a program is installed, installed at the first run, or has no recipe', () => {
  const runner = aRunner({ programs: [{ program: 'claude_code', version: '2.1.0', installed: true }, { program: 'codex', version: '0.5.0', installed: false }] });
  expect(programWords(runner, 'claude_code')).toBe('Installed, version 2.1.0');
  expect(programWords(runner, 'codex')).toBe('Installed at the first run');
  expect(programWords(aRunner(), 'codex')).toContain('no recipe');
});

it('the size shows only when the runner sent both numbers', () => {
  expect(sizeWords(aRunner())).toBe('4 processors, 8192 MiB');
  expect(sizeWords(aRunner({ processors: null }))).toBeNull();
});
