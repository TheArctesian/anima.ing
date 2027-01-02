import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';
import { expect, test } from '../../../test-hub';

test.use({
  reducedMotion: 'reduce',
  hub: async ({ context }, use) => {
    const hub = await installSyntheticHub(context, { fixtures: loaded => ({ ...loaded, extensionsOn: ['projects'] }) });
    await hub.signIn();
    await use(hub);
  },
});

const at = '2026-11-01T09:00:00Z';
const repository = {
  id: '0190f000-0000-7000-8000-000000000011', fullName: 'example/anima', url: 'https://github.com/example/anima',
  defaultBranch: 'main', private: false, archived: false, fork: false, description: 'Devices, sessions and checks.',
  leftOut: false, gone: false, preview: null, primaryLanguage: 'Rust', stars: 2, sizeKib: 110, commitCount: 50,
  lastCommitAt: at, createdAt: at,
};
const project = {
  id: '0190f000-0000-7000-8000-000000000012', name: 'anima', slug: 'anima', subjectKey: repository.fullName,
  syncedAt: at, repositories: [repository], resources: [],
};
const issue = {
  repository: repository.id, number: 42, title: 'Investigate the failed build', open: true, closeReason: null,
  authorLogin: 'riley', labels: ['build'], assignees: [], comments: 1, updatedAt: at,
  url: repository.url + '/issues/42', body: 'Check the package step before retrying.', bodyCut: false,
};
const comment = {
  id: 'first', authorLogin: 'morgan', createdAt: at, url: issue.url + '#issuecomment-1',
  body: 'The package step needs a <version> tag.', bodyCut: false,
};
const run = {
  repository: repository.id, id: 'build', name: 'Package', runNumber: 17, event: 'push', status: 'COMPLETED',
  conclusion: 'FAILURE', branch: 'main', headSha: 'a'.repeat(40), commitTitle: 'Build the client', actorLogin: 'riley',
  fromFork: false, createdAt: at, url: repository.url + '/actions/runs/17',
  rerunnable: true, failedJobsRerunnable: true, cancellable: false,
};
const device = { id: 'studio', name: 'Studio', status: 'UP', maintenance: false, metricsStale: false, work: null };
const connection = (...nodes: unknown[]) => ({
  edges: nodes.map(node => ({ node })), pageInfo: { hasNextPage: false, endCursor: null }, read: { at, stale: false, problem: null },
});
const lists = {
  AccountMacTestBuilders: {
    macTestBuilders: { enabled: true, excluded: [device.id] }, capabilities: [{ os: 'macos', architecture: 'aarch64', device }],
  },
  ForgeIssues: { issues: connection(issue) },
  ForgeWorkflowRuns: { workflowRuns: connection(run) },
  ForgePullRequests: { pullRequests: { ...connection(), mergeMethods: [] } },
};
const failure = { data: null, errors: [{ message: 'The hub could not read its database.', extensions: { code: 'INTERNAL' } }] };

async function setup(page: Page) {
  const reads: string[] = [];
  const comments: unknown[] = [];
  let access = 0;
  let writes = 0;
  let release!: () => void;
  const pending = new Promise<void>(resolve => { release = resolve; });
  await onOperations(page, ['Project', 'ProjectPlain'], route => route.fulfill({ json: { data: { project } } }));
  await onOperations(page, ['ProjectAccess'], route => {
    access++;
    const data = { project: { repositories: [{ id: repository.id, access: 'READY' }] } };
    return route.fulfill({ json: access === 1 ? failure : { data } });
  });
  for (const [operation, data] of Object.entries(lists)) {
    await onOperations(page, [operation], route => {
      reads.push(operation);
      return route.fulfill({ json: { data } });
    });
  }
  await onOperations(page, ['ForgeIssueComments'], async route => {
    comments.push((route.request().postDataJSON() as { variables: unknown }).variables);
    if (comments.length === 1) return route.fulfill({ json: failure });
    await pending;
    return route.fulfill({ json: { data: { issueComments: connection(comment) } } });
  });
  await onOperations(page, [
    'ChangeMacTestBuilders', 'ForgeCreateIssue', 'ForgeAddIssueComment', 'ForgeSetIssueOpen', 'ForgeMergePullRequest',
    'ForgeMergePullRequests', 'ForgeRerunWorkflowRun', 'ForgeRerunFailedWorkflowJobs', 'ForgeCancelWorkflowRun', 'ForgeDispatchWorkflow',
  ], route => {
    writes++;
    return route.abort();
  });
  return { reads, comments, release, access: () => access, writes: () => writes };
}

async function capture(control: Locator, name: string) {
  await expect(control).toBeFocused();
  await expect(control).toHaveCSS('outline-style', 'solid');
  await expect(control).not.toHaveCSS('outline-width', '0px');
  await expect(control).toBeInViewport({ ratio: 1 });
  await expect.poll(() => control.evaluate(node => {
    const rect = node.getBoundingClientRect();
    return [0.1, 0.9].every(x => node.contains(document.elementFromPoint(rect.left + x * rect.width, rect.top + rect.height / 2)));
  })).toBe(true);
  await control.page().screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function retryComments(panel: Locator, state: Awaited<ReturnType<typeof setup>>, tab: string) {
  const page = panel.page();
  const issues = panel.getByRole('list', { name: 'Issues' });
  const title = issues.getByRole('button', { name: issue.title });
  await panel.getByRole('button', { name: 'New issue' }).press(tab);
  await capture(title, 'issue');
  await page.keyboard.press('Enter');
  await expect(title).toHaveAttribute('aria-expanded', 'true');
  await expect(issues).toContainText(issue.body);
  const retry = issues.getByRole('alert').getByRole('button', { name: 'Try again' });
  await expect(retry).toBeVisible();
  const reply = issues.getByRole('textbox', { name: 'Comment', exact: true });
  const draft = 'Check the manifest';
  await page.keyboard.press(tab);
  await expect(retry).toBeFocused();
  await page.keyboard.press(tab);
  await expect(reply).toBeFocused();
  await page.keyboard.type(draft);
  await page.keyboard.press('Shift+' + tab);
  await capture(retry, 'comments-failed');
  try {
    await page.keyboard.press('Enter');
    await expect.poll(() => state.comments.length).toBe(2);
    await expect(retry).toHaveCount(0);
    await expect(reply).toHaveValue(draft);
    await title.press(tab);
    await expect(reply).toBeFocused();
    await page.keyboard.press(process.platform === 'darwin' ? 'Meta+ArrowRight' : 'End');
    await expect.poll(() => reply.evaluate((node: HTMLTextAreaElement) =>
      [node.selectionStart, node.selectionEnd])).toEqual([draft.length, draft.length]);
    await page.keyboard.type(' again');
    await expect(reply).toHaveValue(draft + ' again');
  } finally {
    state.release();
  }
  const loaded = issues.getByRole('list', { name: 'Comments' });
  await expect(loaded).toContainText(comment.body);
  await expect(loaded.getByRole('listitem')).toHaveCount(1);
  await expect(reply).toBeFocused();
  await page.keyboard.type('.');
  await expect(reply).toHaveValue(draft + ' again.');
  await page.keyboard.press(tab);
  await capture(issues.getByRole('button', { name: 'Comment', exact: true }), 'comments-restored');
  for (const request of state.comments) expect(request).toMatchObject({ repository: repository.id, number: issue.number });
}

for (const [width, height, theme] of [[1280, 900, 'dark'], [1024, 820, 'light']] as const) {
  test('DS-11: recover Work access and issue comments while editing in ' + theme, async ({ page, browserName, hub, watch }) => {
    await page.setViewportSize({ width, height });
    await page.addInitScript(choice => localStorage.setItem('anima.theme', choice), theme);
    await page.clock.setFixedTime(new Date('2026-11-01T09:05:00Z'));
    const state = await setup(page);
    await page.goto('/projects/anima?tab=work');
    const panel = page.getByRole('tabpanel', { name: 'Work' });
    const retry = panel.getByRole('alert').getByRole('button', { name: 'Try again' });
    await expect(retry).toBeVisible();
    await page.evaluate(() => document.fonts.ready);
    expect(state.reads).toEqual([]);
    expect(state.comments).toEqual([]);
    const tab = browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
    await page.getByRole('tab', { name: 'Work', selected: true }).press(tab);
    await capture(retry, 'access-failed');
    await page.keyboard.press('Enter');
    const builders = panel.getByRole('region', { name: 'Local GitHub Actions builders' });
    await expect(builders).toContainText('0 of 1 Mac included.');
    await expect(panel.getByRole('list', { name: 'Workflow runs' })).toContainText('Failed');
    await expect(panel.getByRole('region', { name: 'Pull requests' })).toContainText('No open pull requests');
    await expect(panel.getByRole('button', { name: issue.title })).toBeVisible();
    expect(state.access()).toBe(2);
    expect(state.reads.slice().sort()).toEqual(Object.keys(lists).sort());
    await page.screenshot({ path: test.info().outputPath('work.png'), animations: 'disabled', scale: 'css' });
    await retryComments(panel, state, tab);
    expect(state.writes()).toBe(0);
    expect(hub.recording.foreignRequests).toBe(0);
    expect(watch.pageErrors).toEqual([]);
  });
}
