import { fixturePassed } from './component/execution.ts';
import { approved, browserForNative, COMPONENT_FIXTURE, passed, verifiedTransfer, type ArtifactReader } from './artifacts.ts';
import type { Signature } from './impact.ts';

const ownership: [string, RegExp][] = [
  ['DS-14', /\/phone\/|\/mobile\/|\/desktop\/|\/platform\/|^apps\/desktop/],
  ['DS-02', /\/(states|notices)\//],
  ['DS-03', /\/(nav|settings)\/|\/sessions\/live\/|\/hosting\/sections\//],
  ['DS-05', /\/(modal|overlay|menus?|dialogs?)\/|(?:Dialog|Modal|Menu|Popover)\.svelte$/],
  ['DS-04', /\/(forms|tabs|controls)\//],
  ['DS-06', /\/(tables|rows|filters)\//],
  ['DS-09', /\/(charts|events|logs|metrics|process-log)\//],
  ['DS-10', /\/(code|code-kit|chat|agent-threads|agent-usage)\//],
  ['DS-11', /\/(projects|library|extensions|sources|work)\//],
  ['DS-12', /\/(vpn|sessions|terminal|web-interfaces|remote-access)\//],
  ['DS-13', /\/(sign-in|hub-sign-in|access|welcome|hosted|hub-address)\//],
  ['DS-07', /\/(devices|checks|hardware-profiles)\//],
  ['DS-08', /\/(hosting|containers|catalogue|model-[^/]+|application-routes)\//],
  ['DS-03', /\/(notifications|theme|typeface|palette|api-keys|retention|mcp|updates|local-hub|stay-awake)\//],
];

export function phase(path: string): string {
  if (!path.startsWith('apps/client/src/')) return 'DS-14';
  return ownership.find(([, pattern]) => pattern.test(path))?.[0] ?? 'DS-01';
}

export interface Case {
  state: string;
  configuration: string;
  scenario: string;
  expected: string;
  review?: { before: string; after: string; reviewer: string; date: string; decision: 'approved' | 'revise' };
  regression?: { command: string; environment: string; result: 'pass' | 'fail'; evidence: string };
}

export interface Review {
  path: string;
  commit: string;
  trigger: string;
  platform: string;
  capability: string;
  owner: string;
  states: string[];
  configurations: string[];
  fingerprint: string;
  revalidated?: { sha: string; reviewer: string; evidence: string };
  bindings: { scenario: string; blob: string; steps: string }[];
  cases: Case[];
  exclusions: { scope: string; reason: string; reviewer: string; evidence: string; revisit: string }[];
}

export interface Coverage {
  sha: string;
  scenarios: Map<string, string>;
  records: Review[];
  artifacts?: ArtifactReader;
  componentTargets?: ReadonlyMap<string, ReadonlySet<string>>;
}

function unique(values: string[]): boolean {
  return values.length > 0 && values.every(value => value.trim().length > 0) && new Set(values).size === values.length;
}

function eligible(review: Review, inventory: Coverage, surface: Signature): boolean {
  if (review.path !== surface.path || review.fingerprint !== surface.fingerprint) return false;
  if (review.commit === inventory.sha) return true;
  const check = review.revalidated;
  return Boolean(check && check.sha === inventory.sha && check.reviewer.trim() && check.evidence.trim());
}

function bound(review: Review, item: Case, inventory: Coverage) {
  const binding = review.bindings.find(link => link.scenario === item.scenario);
  const component = item.scenario.startsWith('component:');
  if (component && !inventory.componentTargets?.get(item.scenario)?.has(review.path)) return false;
  return !browserForNative(item) && component === (item.configuration === COMPONENT_FIXTURE) && !(component && 'engine' in item) &&
    Boolean(binding && binding.steps.trim() && binding.blob && inventory.scenarios.get(item.scenario) === binding.blob && item.expected.trim());
}

function boundPairs(review: Review, inventory: Coverage) {
  const covered = new Set<string>();
  for (const item of review.cases) {
    if (bound(review, item, inventory)) covered.add(JSON.stringify([item.state, item.configuration]));
  }
  return covered;
}

function missingCases(history: Review[], review: Review | undefined, inventory: Coverage): string[] {
  const covered = review && boundPairs(review, inventory);
  // Carry forward each observed matrix independently. Combining unrelated configurations
  // and states across revisions would invent requirements that were never recorded.
  const missing = new Map<string, string>();
  for (const record of history) {
    for (const state of record.states) {
      for (const configuration of record.configurations) {
        const key = JSON.stringify([state, configuration]);
        if (!covered?.has(key)) missing.set(key, state + ' / ' + configuration);
      }
    }
  }
  return [...missing.values()];
}

function reachable(record: Review): boolean {
  return [record.trigger, record.owner, record.platform, record.capability].every(value => value.trim()) &&
    unique(record.states) && unique(record.configurations);
}

function observation(item: Case) {
  return JSON.stringify([item.state, item.configuration, item.scenario, item.expected]);
}

function hasCases(record: Review, gaps: string[], history: Review[], inventory: Coverage): boolean {
  if (gaps.length || record.exclusions.length || !unique(record.bindings.map(item => item.scenario))) return false;
  if (!record.cases.some(item => item.configuration === COMPONENT_FIXTURE) &&
      record.cases.length !== record.states.length * record.configurations.length) return false;
  const observations = record.cases.map(observation);
  if (!unique(observations) || !record.cases.every(item => bound(record, item, inventory) &&
      history.some(row => row.states.includes(item.state) && row.configurations.includes(item.configuration)))) return false;
  // Several fixtures can assert different obligations for the same pair. Keep every one.
  return history.every(row => row.cases.every(item => item.configuration !== COMPONENT_FIXTURE ||
    observations.includes(observation(item))));
}

function evidence(read: ArtifactReader, review: Review, sha: string) {
  const cases = review.cases;
  const fixtures = cases.filter(item => item.configuration === COMPONENT_FIXTURE);
  const rendered = cases.filter(item => item.configuration !== COMPONENT_FIXTURE);
  const paired = rendered.length > 0 && fixtures.every(fixture => rendered.some(item =>
    /^(?:browser|gallery|screen|swift|android|os-console):/.test(item.scenario) &&
    item.state === fixture.state && item.expected === fixture.expected));
  const design = Boolean(paired && rendered.every(item => approved(read, review, item)));
  const regression = Boolean(paired && rendered.every(item => passed(read, review, item)) &&
    fixtures.every(item => fixturePassed(read, review, item, sha)));
  return { design, regression };
}

/** Each stage needs independent evidence. Never infer approval from a filename or a passing run. */
export function assess(surface: Signature, inventory: Coverage) {
  const history = inventory.records.filter(row => row.path === surface.path);
  const matches = history.filter(row => eligible(row, inventory, surface));
  if (matches.length > 1) throw new Error('Conflicting coverage records for ' + surface.path);
  const review = matches.at(0);
  const discovery = Boolean(review && reachable(review));
  const gaps = missingCases(history, review, inventory);
  const scenarios = Boolean(discovery && review && hasCases(review, gaps, history, inventory));
  const read = inventory.artifacts;
  const verified = scenarios && review && read && verifiedTransfer(read, review, inventory.sha);
  const { design, regression } = verified ? evidence(read, review, inventory.sha) : { design: false, regression: false };
  return { discovery, scenarios, design, regression, gaps, exclusions: review?.exclusions ?? [] };
}

export type Candidate = Signature & ReturnType<typeof assess> & { kind: string; phase: string };
export const measures = ['discovery', 'scenarios', 'design', 'regression'] as const;

export function backlog(rows: Candidate[]) {
  return rows.flatMap(row => measures.filter(measure => !row[measure]).map(measure => ({
    path: row.path, phase: row.phase, measure, missingStates: measure === 'scenarios' ? row.gaps : [],
  })));
}
