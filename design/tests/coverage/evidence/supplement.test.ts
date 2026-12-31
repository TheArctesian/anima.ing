import { withFixturePins } from '../../../src/coverage/artifacts.ts';
import { expect, test } from 'bun:test';
import { example, commit, source } from './example.ts';
import { assess, type Case } from '../../../src/coverage/register.ts';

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

function mixed(changes = {}, report = raw, runner = {}, command = 'node_modules/.bin/vitest run src/lib/nav/nav.test.ts --reporter=json') {
  const result = example('dark', 'browser:demo.spec.ts:focus');
  const { record, inventory, put, item } = result;
  const binding = { scenario, blob: 'test-closure', steps: 'Mount menu' };
  const target = { state: item.state, expected: item.expected, scenario, configuration };
  const execution = put({
    kind: 'vitest-execution', commit, result: 'pass', platform: record.platform, shaBefore: commit, shaAfter: commit, cleanBefore: true, cleanAfter: true,
    command, cwd: '/work/apps/client', exitCode: 0, log: put(report), environment: 'jsdom',
    ...binding, ...target, path: record.path, fingerprint: record.fingerprint, ...runner,
  });
  result.pins.add(execution);
  result.targets.set(scenario, new Set([record.path]));
  const receipt = {
    execution,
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
  if (!fixture.regression) throw new Error('Missing fixture receipt');
  fixture.regression.evidence = put({ ...receipt, state: 'collapsed' });
  expect(check()).toMatchObject({ design: false, regression: false });
});

test('no revalidation of production evidence can substitute for an exact fixture rerun', () => {
  const { inventory, record, put, check } = mixed();
  const sha = 'd'.repeat(40);
  inventory.sha = sha;
  const proof = { path: record.path, fingerprint: record.fingerprint, commit, kind: 'revalidation', reviewer: 'Sam', sha, reason: 'Docs' };
  record.revalidated = { sha, reviewer: 'Sam', evidence: put(proof) };
  expect(check()).toMatchObject({ scenarios: true, regression: false });
});

test('matching fixture evidence still needs a rendered assertion for the same expectation', () => {
  const { fixture, receipt, put, check } = mixed();
  fixture.expected = 'Other assertion';
  if (!fixture.regression) throw new Error('Missing fixture receipt');
  fixture.regression.evidence = put({ ...receipt, expected: fixture.expected });
  expect(check()).toMatchObject({ scenarios: true, design: false, regression: false });
});

test('a missing receipt, changed fixture closure or duplicate observation cannot pass', () => {
  const missing = mixed();
  delete missing.fixture.regression;
  expect(missing.check().regression).toBe(false);
  const changed = mixed();
  changed.inventory.scenarios.set(scenario, 'new');
  expect(changed.check().scenarios).toBe(false);
  const duplicate = mixed();
  duplicate.record.cases.push(duplicate.fixture);
  expect(duplicate.check().scenarios).toBe(false);
});

test('a browser cannot stand in for required native or packaged checks', () => {
  for (const label of ['iOS native', 'packaged macOS']) {
    const { check } = example(label, 'browser:demo.spec.ts:focus');
    expect(check()).toMatchObject({ scenarios: false, design: false, regression: false });
  }
});

test('a valid fixture cannot certify itself, including with a complete execution receipt', () => {
  const { record, check, fixture, item } = mixed();
  record.configurations = [configuration];
  record.cases = [fixture];
  record.bindings = record.bindings.filter(binding => binding.scenario !== item.scenario);
  expect(check()).toMatchObject({ scenarios: true, design: false, regression: false });
});

test('omitting an older fixture from a production-only record keeps the gap open', () => {
  const { record, check, item } = mixed();
  record.configurations = ['dark'];
  record.cases = [item];
  record.bindings = record.bindings.filter(binding => binding.scenario === item.scenario);
  expect(check()).toMatchObject({ scenarios: false, design: false, regression: false, gaps: ['expanded / ' + configuration] });
});

test('a genuine unrelated assertion or missing reachability cannot satisfy the same labels', () => {
  const { targets, check } = mixed();
  targets.clear();
  expect(check()).toMatchObject({ scenarios: false, design: false, regression: false });
  targets.set(scenario, new Set(['apps/client/src/lib/charts/LineChart.svelte']));
  expect(check()).toMatchObject({ scenarios: false, design: false, regression: false });
});

test('an editable wrapper cannot establish runner authority, revision, command or checkout', () => {
  const { check, pins } = mixed();
  pins.clear();
  expect(check().regression).toBe(false);
  for (const runner of [{ shaBefore: 'b'.repeat(40) }, { shaAfter: 'b'.repeat(40) }, { cleanBefore: false }, { cleanAfter: false },
    { command: 'vitest run --reporter=json' }, { cwd: '/other/apps/client' }, { blob: 'old' }, { scenario: 'unrelated' },
    { exitCode: 1 }, { log: 'stale' }, { path: 'different' }, { fingerprint: 'old' }, { state: 'other' }]) {
    expect(mixed({}, raw, runner).check().regression).toBe(false);
  }
  const other = 'node_modules/.bin/vitest run never.test.ts --reporter=json';
  expect(mixed({}, raw, {}, other).check().regression).toBe(false);
});

test('the ledger cannot pin itself and late alterations cannot extend an independent pin set', () => {
  const { files, inventory, pins } = mixed();
  const read = Object.assign((id: string) => files.get(id), { fixturePinned: () => true });
  expect(assess(source, { ...inventory, artifacts: read }).regression).toBe(false);
  const supplied: string[] = [];
  const artifacts = withFixturePins(read, supplied);
  supplied.push(...pins);
  expect(assess(source, { ...inventory, artifacts }).regression).toBe(false);
  expect(assess(source, { ...inventory, artifacts: withFixturePins(read, supplied) }).regression).toBe(true);
});
