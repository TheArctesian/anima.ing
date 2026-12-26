import type { Declaration } from '../coverage/gallery-list.ts';

export const browser = 'apps/client/browser/';
export const engines = ['chromium', 'webkit', 'firefox'] as const;
type Project = typeof engines[number];

interface Suite {
  title: string;
  suites?: Suite[];
  specs: {
    id: string;
    title: string;
    file: string;
    line: number;
    tests: { projectName: string; expectedStatus: string; results: unknown[] }[];
  }[];
}

export interface BrowserCase {
  id: string;
  project: Project;
  path: string;
  line: number;
  titles: string[];
  expectedStatus: string;
  declarationId: string;
}

export function dynamicBrowser(row: Declaration) {
  return row.kind === 'browser' && row.dynamic && row.path.startsWith(browser);
}

function location(path: string, line: number) {
  if (!/^apps\/client\/browser\/(?:[\w-]+\/)*[\w.-]+\.spec\.ts$/.test(path) || path.includes('..')
      || !Number.isSafeInteger(line) || line < 1) throw new Error('Invalid browser source location');
  return path.slice(browser.length) + ':' + line;
}

export function targets(catalogue: readonly Declaration[]) {
  return catalogue.filter(dynamicBrowser).map(row => location(row.path, row.line));
}

export function source(catalogue: readonly Declaration[], path: string, line: number) {
  location(path, line);
  const matches = catalogue.filter(row => dynamicBrowser(row) && row.path === path && row.line === line);
  if (matches.length !== 1) throw new Error('Expected one dynamic browser declaration');
  return matches[0];
}

// Playwright merges project entries in a combined JSON report, retaining only
// one test ID. Use --project for each engine so every key carries its actual ID.
export function browserCases(report: unknown, catalogue: readonly Declaration[], project: Project) {
  const { suites, errors } = report as { suites: Suite[]; errors: unknown[] };
  if (!Array.isArray(errors) || errors.length || !Array.isArray(suites)) throw new Error('Failed Playwright listing');
  const cases: BrowserCase[] = [];
  function visit(suite: Suite, parents: string[]) {
    const titles = [...parents, suite.title];
    for (const { id, title, file, line, tests } of suite.specs) {
      if (tests.length !== 1 || tests[0].projectName !== project || !Array.isArray(tests[0].results) || tests[0].results.length) {
        throw new Error('Expected a per-engine listing without execution results');
      }
      const path = browser + file.replaceAll('\\', '/');
      const declarationId = source(catalogue, path, line).id;
      cases.push({ id, project, path, line, titles: [...titles, title], expectedStatus: tests[0].expectedStatus, declarationId });
    }
    for (const child of suite.suites ?? []) visit(child, titles);
  }
  for (const suite of suites) visit(suite, []);
  return cases;
}

function validate(item: BrowserCase, catalogue: readonly Declaration[]) {
  const { id, project, path, line, titles, expectedStatus, declarationId } = item;
  if (typeof id !== 'string' || !id.trim() || !engines.includes(project)
      || !['passed', 'failed', 'skipped'].includes(expectedStatus)) throw new Error('Invalid case metadata');
  if (!Array.isArray(titles) || titles.length < 2 || !titles.every(title => typeof title === 'string' && title.trim())
      || titles[0].replaceAll('\\', '/') !== path.slice(browser.length)) throw new Error('Invalid browser title path');
  if (source(catalogue, path, line).id !== declarationId) throw new Error('Unknown browser declaration');
}

export function validateCases(cases: BrowserCase[], catalogue: readonly Declaration[]) {
  if (!Array.isArray(cases) || !cases.length) throw new Error('No dynamic cases');
  const seen = new Set<string>();
  const variants = new Map<string, Set<Project>>();
  for (const item of cases) {
    validate(item, catalogue);
    const key = JSON.stringify([item.declarationId, item.titles]);
    const projects = variants.get(key) ?? new Set<Project>();
    if (seen.has(item.id) || projects.has(item.project)) throw new Error('Duplicate browser case');
    seen.add(item.id);
    projects.add(item.project);
    variants.set(key, projects);
  }
  for (const projects of variants.values()) {
    if (projects.size !== engines.length) throw new Error('Incomplete browser project matrix');
  }
}
