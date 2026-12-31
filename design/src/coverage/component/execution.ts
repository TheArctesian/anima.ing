import { posix } from 'node:path';
import { artifact, COMPONENT_FIXTURE, manifest, type ArtifactReader } from '../artifacts.ts';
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
    if (!complete(data)) return false;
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

function vitest(command: string) {
  return !/[;&|<>$`\\\n\r]/.test(command) && /^(?:nice -n \d+ )?(?:node_modules\/\.bin\/)?vitest run /.test(command) &&
    / --reporter(?:=| )json(?: |$)/.test(command);
}

// Supplemental proof has a distinct manifest and always needs a fresh run on this revision.
export function fixturePassed(read: ArtifactReader, record: Review, item: Case, sha: string) {
  if (!exactTarget(record, item, sha)) return false;
  const binding = record.bindings.find(row => row.scenario === item.scenario);
  const run = item.regression;
  if (!binding || run?.result !== 'pass' || !run.environment.trim() || !vitest(run.command)) return false;
  const receipt = manifest(read, run.evidence, {
    ...binding, kind: 'fixture', commit: sha, fingerprint: record.fingerprint, path: record.path,
    platform: record.platform, state: item.state, configuration: item.configuration, expected: item.expected,
    command: run.command, environment: run.environment, result: 'pass', exitCode: 0,
  });
  const cwd = receipt?.cwd;
  const bytes = receipt && artifact(read, receipt.log);
  return Boolean(bytes && typeof cwd === 'string' && cwd.startsWith('/') && cwd.endsWith('/apps/client') &&
    matches(bytes, cwd, item.scenario));
}
