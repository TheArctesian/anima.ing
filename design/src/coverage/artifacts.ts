import { createHash } from 'node:crypto';
import type { Case, Review } from './register.ts';

/** Resolve a digest in the trusted evidence ledger. Never accept a path supplied by a review. */
export type ArtifactReader = (sha256: string) => Uint8Array | undefined;
const pinned = new WeakMap<ArtifactReader, ReadonlySet<string>>();

/** Only a trusted caller can supply pins obtained independently of the scanned tree and evidence ledger. */
export function withFixturePins(read: ArtifactReader, trusted: readonly string[]): ArtifactReader {
  const reader = (id: string) => read(id);
  pinned.set(reader, new Set(trusted));
  return reader;
}

export function fixturePinned(read: ArtifactReader, id: string): boolean {
  return pinned.get(read)?.has(id) === true;
}

export function artifact(read: ArtifactReader, id: unknown) {
  if (typeof id !== 'string' || !/^[a-f0-9]{64}$/.test(id)) return;
  const bytes = read(id);
  if (bytes?.length && createHash('sha256').update(bytes).digest('hex') === id) return Buffer.from(bytes);
}

export function manifest(read: ArtifactReader, id: string, expected: Record<string, string | number>) {
  const bytes = artifact(read, id);
  if (!bytes) return;
  try {
    const data = JSON.parse(bytes.toString('utf8')) as Record<string, unknown> | null;
    if (data && Object.entries(expected).every(([key, value]) => data[key] === value)) return data;
  } catch {
    // Malformed evidence earns no credit. Keep the affected measure on the backlog.
  }
}

function commit(value: unknown): boolean {
  return typeof value === 'string' && /^[0-9a-f]{40}$/.test(value);
}

export const COMPONENT_FIXTURE = 'Vitest component fixture';

export function browserForNative(item: Case) {
  return /\b(?:native|packaged)\b/iu.test(item.configuration) &&
    ('engine' in item || /^(?:browser|playwright|gallery|screen):/.test(item.scenario));
}

function subject(record: Review, item: Case) {
  const binding = record.bindings.find(row => row.scenario === item.scenario);
  if (item.scenario.startsWith('component:') || item.configuration === COMPONENT_FIXTURE) return;
  if (!binding || !commit(record.commit) || browserForNative(item)) return;
  return {
    path: record.path, commit: record.commit, fingerprint: record.fingerprint, platform: record.platform,
    scenario: item.scenario, blob: binding.blob, steps: binding.steps, state: item.state,
    configuration: item.configuration, expected: item.expected,
  };
}

/** Check the capture container without decoding untrusted pixel data. Human review remains required. */
function png(bytes: Buffer | undefined): boolean {
  if (!bytes || bytes.subarray(0, 16).toString('hex') !== '89504e470d0a1a0a0000000d49484452') return false;
  if (bytes.length < 58 || !bytes.readUInt32BE(16) || !bytes.readUInt32BE(20)) return false;
  let image = false;
  for (let offset = 33; offset + 12 <= bytes.length;) {
    const length = bytes.readUInt32BE(offset);
    const name = bytes.toString('latin1', offset + 4, offset + 8);
    offset += length + 12;
    if (name === 'IDAT' && length > 0) image = true;
    if (name === 'IEND') return image && length === 0 && offset === bytes.length;
  }
  return false;
}

export function approved(read: ArtifactReader, record: Review, item: Case): boolean {
  const review = item.review;
  const target = subject(record, item);
  if (!target || review?.decision !== 'approved' || !review.reviewer.trim()) return false;
  if (!/^\d{4}-\d{2}-\d{2}$/.test(review.date) || !Number.isFinite(Date.parse(review.date))) return false;
  const fields = { ...target, reviewer: review.reviewer, date: review.date, decision: review.decision };
  const before = manifest(read, review.before, { ...fields, kind: 'before' });
  const after = manifest(read, review.after, { ...fields, kind: 'after', capturedAt: record.commit });
  if (!before || !after || !commit(before.capturedAt) || before.capturedAt === record.commit) return false;
  return png(artifact(read, before.image)) && png(artifact(read, after.image));
}

export function passed(read: ArtifactReader, record: Review, item: Case): boolean {
  const run = item.regression;
  const target = subject(record, item);
  if (!target || run?.result !== 'pass' || !run.command.trim() || !run.environment.trim()) return false;
  const report = manifest(read, run.evidence, {
    ...target, kind: 'regression', result: run.result, exitCode: 0, command: run.command, environment: run.environment,
  });
  return Boolean(report && artifact(read, report.log)?.toString('utf8').trim());
}

/** Existing discovery can transfer, but approvals and passing results require a durable new comparison. */
export function verifiedTransfer(read: ArtifactReader, record: Review, sha: string): boolean {
  if (record.commit === sha) return true;
  const check = record.revalidated;
  if (!check || check.sha !== sha || !commit(sha) || !check.reviewer.trim()) return false;
  const proof = manifest(read, check.evidence, {
    kind: 'revalidation', path: record.path, fingerprint: record.fingerprint, commit: record.commit,
    sha, reviewer: check.reviewer,
  });
  return typeof proof?.reason === 'string' && Boolean(proof.reason.trim());
}
