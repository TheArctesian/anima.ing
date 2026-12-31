export const gallery = 'apps/client/browser/gallery/';

export interface Declaration {
  id: string;
  path: string;
  line: number;
  title: string;
  kind: string;
  dynamic: boolean;
}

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

export interface GalleryCase {
  id: string;
  project: string;
  path: string;
  line: number;
  titles: string[];
  expectedStatus: string;
  declarationId: string | null;
  screenId: string | null;
}

function sourcePath(spec: Suite['specs'][number]) {
  const file = spec.file.replaceAll('\\', '/');
  if (!/^[\w./-]+\.gallery\.ts$/.test(file) || file.startsWith('/') || file.includes('..') || !Number.isSafeInteger(spec.line) || spec.line < 1) {
    throw new Error('Unexpected gallery source location');
  }
  return gallery + file;
}

function unique(rows: Declaration[]) {
  return rows.length === 1 ? rows[0].id : null;
}

function screen(path: string, title: string, catalogue: readonly Declaration[]) {
  // The root runner numbers SCREENS from sibling screens*.ts modules. Other
  // galleries reuse labels, so only consider inputs declared in that test file.
  const main = path === gallery + 'gallery.gallery.ts';
  const name = title.replace(/^\d+-([^.]+)\.png$/, '$1').replace(/\.png$/, '');
  const key = path === gallery + 'pictures/extensions.gallery.ts' ? name.replace(/-(light|dark)$/, '') : name;
  return unique(catalogue.filter(row => {
    if (row.kind !== 'screen' || row.dynamic || row.title !== key) return false;
    return main ? row.path.startsWith(gallery) && /^(?:[^/]+\/)*screens(?:-[^/]+)?\.ts$/.test(row.path.slice(gallery.length))
      : row.path === path;
  }));
}

export function sourceLinks(item: Pick<GalleryCase, 'path' | 'line' | 'titles'>, catalogue: readonly Declaration[]) {
  const { path, line, titles } = item;
  const title = titles[titles.length - 1];
  const declarationId = unique(catalogue.filter(row => row.kind === 'gallery' && row.path === path
    && row.line === line && (row.dynamic || row.title === title)));
  return { declarationId, screenId: screen(path, title, catalogue) };
}

/**
 * Parse the single-project gallery's Playwright --list --reporter=json output.
 * Supply scenarios from the same checkout. This enumerates only the selected
 * cases. It never implies execution, gate availability, completeness or approval.
 */
export function galleryCases(report: unknown, catalogue: readonly Declaration[]): GalleryCase[] {
  const { suites, errors } = report as { suites: Suite[]; errors: unknown[] };
  if (!Array.isArray(errors) || errors.length || !Array.isArray(suites)) throw new Error('Invalid or failed Playwright listing');
  const seen = new Set<string>();
  const cases: GalleryCase[] = [];
  let engine: string | undefined;
  function visit(suite: Suite, parents: string[]) {
    const titles = [...parents, suite.title];
    for (const spec of suite.specs) {
      const { id, line, title, tests } = spec;
      const path = sourcePath(spec);
      if (typeof id !== 'string' || !id.trim() || seen.has(id)) throw new Error('Missing or duplicate Playwright case ID');
      seen.add(id);
      if (tests.length !== 1 || !tests[0].projectName || !tests[0].expectedStatus || tests[0].results.length !== 0) {
        throw new Error('Expected a single-project Playwright listing without execution results');
      }
      const { projectName: project, expectedStatus } = tests[0];
      engine ??= project;
      if (project !== engine) throw new Error('Mixed Playwright projects');
      const item = { id, project, path, line, titles: [...titles, title], expectedStatus };
      cases.push({ ...item, ...sourceLinks(item, catalogue) });
    }
    for (const child of suite.suites ?? []) visit(child, titles);
  }
  for (const suite of suites) visit(suite, []);
  if (!cases.length) throw new Error('Empty gallery listing');
  return cases;
}
