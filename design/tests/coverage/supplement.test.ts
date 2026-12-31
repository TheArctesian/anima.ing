import { expect, test } from 'bun:test';
import { example, commit } from './example.ts';
import type { Case } from '../../src/coverage/register.ts';

const configuration = 'Vitest component fixture';
const path = 'apps/client/src/lib/nav/nav.test.ts';
const scenario = 'component:' + path + ':Menu%20%3E%20opens';
const assertion = { status: 'passed', ancestorTitles: ['Menu'], title: 'opens', fullName: 'Menu opens', failureMessages: [] };
const suite = { name: '/work/' + path, status: 'passed', assertionResults: [assertion] };
const raw = {
  success: true, numTotalTests: 1, numPassedTests: 1, numFailedTests: 0, numPendingTests: 0, numTodoTests: 0,
  numTotalTestSuites: 2, numPassedTestSuites: 2, numFailedTestSuites: 0, numPendingTestSuites: 0,
  testResults: [suite],
};

function mixed(changes = {}, report = raw) {
  const result = example('dark', 'browser:demo.spec.ts:focus');
  const { record, inventory, put, item } = result;
  const binding = { scenario, blob: 'test-closure', steps: 'Mount menu' };
  const command = 'vitest run --reporter=json';
  const target = { state: item.state, expected: item.expected, scenario, configuration };
  const receipt = {
    ...target, ...binding, commit, path: record.path, fingerprint: record.fingerprint, platform: record.platform,
    kind: 'fixture', command, environment: 'jsdom', cwd: '/work/apps/client', result: 'pass', exitCode: 0, log: put(report),
  };
  const fixture: Case = {
    ...target, regression: { command, environment: 'jsdom', result: 'pass', evidence: put({ ...receipt, ...changes }) },
  };
  inventory.scenarios.set(scenario, binding.blob);
  inventory.records.push({
    ...record, commit: 'b'.repeat(40), configurations: [configuration], bindings: [binding], cases: [fixture],
  });
  record.configurations.push(configuration);
  record.bindings.push(binding);
  record.cases.push(fixture);
  return { ...result, fixture, receipt };
}

test('an exact fixture execution and independently approved production proof for its state can coexist', () => {
  const { check, item, fixture } = mixed();
  expect(check()).toMatchObject({ scenarios: true, design: true, regression: true });
  delete item.review;
  expect(check()).toMatchObject({ design: false, regression: true });
  delete item.regression;
  expect(check().regression).toBe(false);
  delete fixture.regression;
  expect(check().regression).toBe(false);
});

test('a second historical fixture in the same state cannot disappear, nor can a native obligation', () => {
  for (const missing of [{ scenario: scenario + '2' }, { expected: 'Focus moved' }, { configuration: 'iOS native' }]) {
    const { check, inventory, fixture } = mixed();
    const prior = inventory.records[1];
    prior.cases = [{ ...fixture, ...missing }];
    prior.configurations = [prior.cases[0].configuration];
    expect(check().scenarios).toBe(false);
  }
});

test('stale, partial, wrong-revision or corrupt fixture evidence cannot pass', () => {
  for (const changes of [{ commit: 'c'.repeat(40) }, { blob: 'old' }, { exitCode: 1 }, { log: 'missing' },
    { path: 'other' }, { expected: 'other' }, { cwd: '/elsewhere/apps/client' }, { command: 'echo passed' }]) {
    expect(mixed(changes).check().regression).toBe(false);
  }
  const { files, receipt, check } = mixed();
  files.set(receipt.log, Buffer.from('tampered'));
  expect(check().regression).toBe(false);
});

test('only a complete successful report with one exact nested test earns fixture execution credit', () => {
  for (const changes of [{ success: false }, { numFailedTestSuites: 1 }, { numPendingTests: 1 }, { numTotalTests: 2 },
    { numTodoTests: 1 }, { testResults: [] }, { testResults: [{ ...suite, name: '/other/' + path }] },
    { numTotalTests: 2, numPassedTests: 2, testResults: [suite, suite] }]) {
    expect(mixed({}, { ...raw, ...changes }).check().regression).toBe(false);
  }
  for (const changes of [{ status: 'failed' }, { fullName: 'other' }, { ancestorTitles: ['other'] }, { title: 'other' }]) {
    const testResults = [{ ...suite, assertionResults: [{ ...assertion, ...changes }] }];
    expect(mixed({}, { ...raw, testResults }).check().regression).toBe(false);
  }
});

test('a valid rendered case in a different state cannot stand in for a fixture', () => {
  const { record, fixture, receipt, put, check, inventory } = mixed();
  record.configurations = ['dark'];
  fixture.state = 'collapsed';
  inventory.records[1].states = ['collapsed'];
  fixture.regression!.evidence = put({ ...receipt, state: 'collapsed' });
  expect(check()).toMatchObject({ design: false, regression: false });
});
