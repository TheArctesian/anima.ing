import { withFixturePins } from '../../../src/coverage/artifacts.ts';
import { createHash } from 'node:crypto';
import { assess, type Case, type Review } from '../../../src/coverage/register.ts';

export const source = { path: 'apps/client/src/lib/nav/Nav.svelte', fingerprint: 'surface', blob: 'source' };
export const commit = 'a'.repeat(40);
const frame = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=', 'base64');

export function example(configuration = 'dark', id = 'sidebar') {
  const files = new Map<string, Buffer>();
  function put(value: object) {
    const bytes = Buffer.isBuffer(value) ? value : Buffer.from(JSON.stringify(value));
    const id = createHash('sha256').update(bytes).digest('hex');
    files.set(id, bytes);
    return id;
  }
  const binding = { scenario: id, steps: 'Open Settings', blob: 'harness' };
  const scenario = { scenario: binding.scenario, configuration, state: 'expanded', expected: 'Names visible' };
  const target = { ...binding, ...scenario, path: source.path, fingerprint: source.fingerprint, commit, platform: 'web' };
  const decision = { decision: 'approved' as const, reviewer: 'Alex', date: '2026-12-24' };
  const image = put(frame);
  const capture = { ...target, ...decision, image };
  const before = put({ ...capture, kind: 'before', capturedAt: 'b'.repeat(40) });
  const after = put({ ...capture, kind: 'after', capturedAt: commit });
  const run = { result: 'pass' as const, command: 'bun run gallery', environment: 'WebKit' };
  const log = put(Buffer.from('sidebar expanded dark passed'));
  const report = { ...target, ...run, kind: 'regression', exitCode: 0, log };
  const item: Case = { ...scenario, review: { ...decision, before, after }, regression: { ...run, evidence: put(report) } };
  const record: Review = {
    ...source, commit, platform: 'web', owner: 'DS-03', trigger: binding.steps, capability: 'Signed in',
    configurations: [configuration], states: ['expanded'], bindings: [binding], cases: [item], exclusions: [],
  };
  const targets = new Map<string, Set<string>>();
  const inventory = { componentTargets: targets, sha: commit, scenarios: new Map([[binding.scenario, binding.blob]]), records: [record] };
  const pins = new Set<string>();
  const read = (id: string) => files.get(id);
  const check = () => assess(source, { ...inventory, artifacts: withFixturePins(read, [...pins]) });
  return { check, targets, pins, inventory, put, files, image, log, capture, report, item, record, before, after, decision, run };
}
