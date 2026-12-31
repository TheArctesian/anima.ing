import { expect, test } from 'bun:test';
import { approved, passed } from '../../src/coverage/artifacts.ts';
import { assess } from '../../src/coverage/register.ts';
import { example, source, commit } from './evidence/example.ts';

test('only retrievable, content-addressed evidence can complete the corresponding measures', () => {
  const { inventory, check, files, image, log } = example();
  expect(assess(source, inventory)).toMatchObject({ scenarios: true, design: false, regression: false });
  expect(check()).toMatchObject({ design: true, regression: true });
  files.set(image, Buffer.from('changed'));
  expect(check()).toMatchObject({ design: false, regression: true });
  files.delete(log);
  expect(check()).toMatchObject({ design: false, regression: false });
});

test('one placeholder, mismatched reviewer or unrelated image cannot supply both sides of a comparison', () => {
  const { check, put, item, decision, before, after, capture } = example();
  item.review = { ...decision, before, after: before };
  expect(check().design).toBe(false);
  item.review = { ...decision, reviewer: 'Pat', before, after };
  expect(check().design).toBe(false);
  const bad = put({ ...capture, kind: 'after', capturedAt: commit, image: put(Buffer.from('fake')) });
  item.review = { ...decision, before, after: bad };
  expect(check().design).toBe(false);
});

test('a failed run, stale configuration or changed assertion cannot transfer credit', () => {
  const { check, put, item, run, report } = example();
  for (const changed of [{ exitCode: 1 }, { configuration: 'light' }, { commit: 'c'.repeat(40) }]) {
    item.regression = { ...run, evidence: put({ ...report, ...changed }) };
    expect(check()).toMatchObject({ design: true, regression: false });
  }
  item.regression = { ...run, evidence: put(report) };
  item.expected = 'Other content';
  expect(check()).toMatchObject({ design: false, regression: false });
});

test('evidence transfer requires a matching comparison linked to both revisions', () => {
  const { check, put, record, inventory } = example();
  const sha = 'd'.repeat(40);
  inventory.sha = sha;
  record.revalidated = { sha, reviewer: 'Sam', evidence: 'unchecked' };
  expect(check()).toMatchObject({ discovery: true, scenarios: true, design: false, regression: false });
  record.revalidated.evidence = put({ ...source, commit, kind: 'revalidation', reviewer: 'Sam', sha, reason: 'Docs only' });
  expect(check()).toMatchObject({ design: true, regression: true });
});

test('component declarations cannot fill application cases or certify rendered output', () => {
  const { check, inventory, item, record } = example();
  const id = 'component:apps/client/src/lib/demo.test.ts:focus';
  inventory.componentTargets.set(id, new Set([source.path]));
  inventory.scenarios.set(id, record.bindings[0].blob);
  record.bindings[0].scenario = id;
  item.scenario = id;
  expect(check()).toMatchObject({ scenarios: false, design: false, regression: false });
  record.configurations = ['Vitest component fixture'];
  item.configuration = record.configurations[0];
  expect(check()).toMatchObject({ scenarios: true, design: false, regression: false });
  Object.assign(item, { engine: 'webkit' });
  expect(check()).toMatchObject({ scenarios: false, design: false, regression: false });
});

test('a browser binding cannot satisfy the component fixture configuration even with matching evidence', () => {
  const id = 'browser:apps/client/browser/demo.spec.ts:focus';
  const { check } = example('Vitest component fixture', id);
  expect(check()).toMatchObject({
    scenarios: false, design: false, regression: false, gaps: ['expanded / Vitest component fixture'],
  });
});

test('fixture-labelled evidence is ineligible even when read outside matrix assessment', () => {
  for (const id of ['browser:demo.spec.ts:focus', 'swift:DemoTests:focus']) {
    const { files, record, item } = example('Vitest component fixture', id);
    const read = (digest: string) => files.get(digest);
    expect(approved(read, record, item)).toBe(false);
    expect(passed(read, record, item)).toBe(false);
  }
});
