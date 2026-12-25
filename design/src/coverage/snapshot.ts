import { discover } from './discover.ts';
import { namedScenarios } from './scenarios.ts';
import { changes, impact, type Signature } from './impact.ts';
import { assess, backlog, phase, type Review } from './register.ts';
import type { Snapshot } from './revision.ts';

export interface Checkpoint {
  sha: string;
  surfaces: Signature[];
  scenarios: { id: string; blob: string; fingerprint: string }[];
}

export function collect(tree: Snapshot, records: Review[]) {
  const { read, sha, blobs } = tree;
  const candidates = discover('.', [...blobs.keys()], read);
  const { graph, fingerprint } = impact(tree);
  const catalogue = namedScenarios([...blobs.keys()], read).map(item => ({ ...item, blob: blobs.get(item.path) ?? '', fingerprint: fingerprint(item.path) }));
  const known = new Map(catalogue.filter(row => row.kind !== 'unresolved' && !row.dynamic && row.blob).map(row => [row.id, row.fingerprint]));
  const evidence = { sha, records, scenarios: known };
  const surfaces = candidates.map(item => {
    const signature = { ...item, blob: blobs.get(item.path) ?? '', fingerprint: fingerprint(item.path) };
    return { ...signature, phase: phase(item.path), ...assess(signature, evidence) };
  });
  return { sha, surfaces, scenarios: catalogue, graph, backlog: backlog(surfaces) };
}

export function compare(previous: Checkpoint, current: Checkpoint) {
  const identify = (item: {id: string; fingerprint: string; blob: string}) => ({ path: item.id, blob: item.blob, fingerprint: item.fingerprint });
  return {
    from: previous.sha,
    to: current.sha,
    surfaces: changes(previous.surfaces, current.surfaces),
    scenarios: changes(previous.scenarios.map(identify), current.scenarios.map(identify)),
  };
}
