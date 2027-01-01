import { posix } from 'node:path';
import { artifact, COMPONENT_FIXTURE, fixturePinned, manifest, type ArtifactReader } from '../artifacts.ts';
import type { Case, Review } from '../register.ts';

interface Assertion {
  status: string; title: string; ancestorTitles: string[]; fullName: string; failureMessages: unknown[];
}
interface Suite { name: string; status: string; assertionResults: Assertion[] }
interface Report {
  success: boolean; numPassedTestSuites: number; numTotalTestSuites: number; numFailedTestSuites: number;
  numPendingTestSuites: number; numPassedTests: number; numTotalTests: number; numFailedTests: number;
  numPendingTests: number; numTodoTests: number; testResults: Suite[];
}

function complete(data: Report) {
  return data.success === true && Number.isSafeInteger(data.numTotalTestSuites) &&
    data.numTotalTestSuites >= data.testResults.length && data.numPassedTestSuites === data.numTotalTestSuites &&
    data.numFailedTestSuites === 0 && data.numPendingTestSuites === 0 &&
    data.numPassedTests === data.numTotalTests && data.numFailedTests === 0 &&
    data.numPendingTests === 0 && data.numTodoTests === 0 && Array.isArray(data.testResults);
}

function identity(path: string, row: Assertion) {
  if (row.status !== 'passed' || !Array.isArray(row.failureMessages) || row.failureMessages.length ||
      !Array.isArray(row.ancestorTitles)) return;
  const parts = [...row.ancestorTitles, row.title];
  if (!parts.every(value => typeof value === 'string' && value.trim()) || row.fullName !== parts.join(' ')) return;
  return 'component:apps/client/' + path + ':' + encodeURIComponent(parts.join(' > '));
}

// Resolve against the runner's exact working directory, never a basename or a partial test title.
function matches(bytes: Buffer, cwd: string, scenario: string) {
  try {
    const data: Report = JSON.parse(bytes.toString('utf8'));
    if (!complete(data) || data.testResults.length !== 1) return false;
    const ids = new Set<string>();
    for (const suite of data.testResults) {
      if (suite.status !== 'passed' || !suite.name.startsWith(cwd + '/') || !Array.isArray(suite.assertionResults)) return false;
      const path = suite.name.slice(cwd.length + 1);
      if (!path || !suite.assertionResults.length || posix.normalize(suite.name) !== suite.name) return false;
      for (const row of suite.assertionResults) {
        const id = identity(path, row);
        if (!id || ids.has(id)) return false;
        ids.add(id);
      }
    }
    return ids.size === data.numTotalTests && ids.has(scenario);
  } catch {
    return false;
  }
}

function exactTarget(record: Review, item: Case, sha: string) {
  return sha === record.commit && /^[0-9a-f]{40}$/.test(sha) && item.scenario.startsWith('component:') &&
    item.configuration === COMPONENT_FIXTURE && !('engine' in item) && !item.review;
}

// Support a narrow, unambiguous invocation. No shell, implicit suite or alternative filter.
function vitest(command: string, scenario: string) {
  const path = /^component:apps\/client\/([a-zA-Z0-9._/-]+\.test\.ts):/.exec(scenario)?.[1];
  return Boolean(path && posix.normalize(path) === path && path.startsWith('src/lib/') &&
    command === 'node_modules/.bin/vitest run ' + path + ' --reporter=json');
}

function attested(read: ArtifactReader, receipt: Record<string, unknown>, fields: Record<string, string | number>) {
  const { execution, log, cwd } = receipt;
  if (typeof execution !== 'string' || !fixturePinned(read, execution) ||
      typeof log !== 'string' || typeof cwd !== 'string') return false;
  // An authoritative runner records checkout and process metadata independently.
  // Its content hash comes from outside the ledger. Never trust the review's own digest alone.
  const proof = manifest(read, execution, {
    ...fields, kind: 'vitest-execution', shaBefore: fields.commit, shaAfter: fields.commit, log, cwd,
  });
  return proof?.cleanBefore === true && proof.cleanAfter === true;
}

// Supplemental proof has a distinct manifest and always needs a fresh run on this revision.
export function fixturePassed(read: ArtifactReader, record: Review, item: Case, sha: string) {
  if (!exactTarget(record, item, sha)) return false;
  const binding = record.bindings.find(row => row.scenario === item.scenario);
  const run = item.regression;
  if (!binding || run?.result !== 'pass' || !run.environment.trim() || !vitest(run.command, item.scenario)) return false;
  const fields = {
    scenario: item.scenario, steps: binding.steps, blob: binding.blob, commit: sha, fingerprint: record.fingerprint, path: record.path,
    platform: record.platform, state: item.state, configuration: item.configuration, expected: item.expected,
    command: run.command, environment: run.environment, result: 'pass', exitCode: 0,
  };
  const receipt = manifest(read, run.evidence, { ...fields, kind: 'fixture' });
  if (!receipt || !attested(read, receipt, fields)) return false;
  const cwd = receipt.cwd;
  const bytes = artifact(read, receipt.log);
  return Boolean(bytes && typeof cwd === 'string' && cwd.startsWith('/') && cwd.endsWith('/apps/client') &&
    matches(bytes, cwd, item.scenario));
}
