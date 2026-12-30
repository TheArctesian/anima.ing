import { expect, test, type Locator, type Page } from '@playwright/test';
import { getOperationAST, parse } from 'graphql';
import { fakeForgeHub, NOW } from '../../../../src/lib/projects/forge/forge.fixture';
import { FIXTURE_PROJECTS } from '../../../../src/lib/projects/projects.fixture';
import { onOperations } from '../../../gallery/steps';
import { installSyntheticHub } from '../../../synthetic/synthetic-hub';

const button = (root: Page | Locator, name: string) => root.getByRole('button', { name, exact: true });
const reads = [
  'ProjectAccess', 'AccountMacTestBuilders', 'ForgeWorkflowRuns', 'ForgeWorkflows', 'ForgePullRequests',
  'ForgeIssues', 'ForgeIssueComments', 'ForgeBranches', 'ForgeCodeDirectory', 'ForgeCodeFile',
];

// The same in-memory forge used by WorkTab's component tests. Only reads are forwarded to the fixture.
async function openProject(page: Page, theme: string, tab: 'work' | 'code', paused = false) {
  const hub = await installSyntheticHub(page.context(), { fixtures: loaded => ({ ...loaded, extensionsOn: ['projects'] }) });
  await hub.signIn();
  const forge = fakeForgeHub();
  forge.data.buildersEnabled = true;
  if (paused) forge.data.access = 'PAUSED';
  const errors: string[] = [];
  const writes: string[] = [];
  page.on('pageerror', error => errors.push(error.message));
  await onOperations(page, ['Project', 'ProjectPlain'], route => route.fulfill({ json: { data: { project: FIXTURE_PROJECTS[0] } } }));
  await onOperations(page, reads, async route => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables?: Record<string, unknown> };
    const document = parse(query);
    const operation = getOperationAST(document);
    if (operation?.operation !== 'query') throw new Error('Expected a forge query');
    const result = await forge.request({ ...document, definitions: [operation] }, variables ?? {});
    if (!result.ok) throw new Error(result.error.message);
    await route.fulfill({ json: { data: result.value } });
  });
  await page.route('**/graphql', async route => {
    if (route.request().method() !== 'POST') return route.fallback();
    const { query } = route.request().postDataJSON() as { query: string };
    const operation = getOperationAST(parse(query));
    const name = operation?.name?.value ?? '';
    if (operation?.operation !== 'mutation' || !(name.startsWith('Forge') || name === 'ChangeMacTestBuilders')) return route.fallback();
    writes.push(name);
    await route.abort('blockedbyclient');
  });
  await page.clock.setFixedTime(NOW);
  await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
  await page.goto('/projects/acme-site?tab=' + tab);
  await expect(page.getByRole('tab', { name: tab === 'work' ? 'Work' : 'Code', exact: true })).toHaveAttribute('aria-selected', 'true');
  await expect(page.locator('html')).toHaveAttribute('data-theme', theme);
  await page.evaluate(() => document.fonts.ready);
  return {
    calls: forge.calls,
    check() {
      expect(writes).toEqual([]);
      expect(errors).toEqual([]);
      expect(hub.recording.foreignRequests).toBe(0);
    },
  };
}

async function capture(page: Page, name: string) {
  await page.screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function keyboardFocus(control: Locator) {
  await expect(control).toBeFocused();
  await expect.poll(() => control.evaluate(node => node.matches(':focus-visible'))).toBe(true);
  await expect(control).toHaveCSS('outline-style', 'solid');
  await expect.poll(() => control.evaluate(node => parseFloat(getComputedStyle(node).outlineWidth))).toBeGreaterThanOrEqual(2);
}

async function openDialog(page: Page, opener: string, title = opener) {
  const trigger = button(page, opener);
  await trigger.scrollIntoViewIfNeeded();
  // Enter from real keyboard navigation so the modal inherits the opener's focus indication.
  const tab = test.info().project.name === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab';
  await trigger.press('Shift+' + tab);
  await expect(trigger).not.toBeFocused();
  await page.keyboard.press(tab);
  await keyboardFocus(trigger);
  await page.keyboard.press('Enter');
  const dialog = page.getByRole('dialog', { name: title, exact: true });
  await keyboardFocus(button(dialog, 'Cancel'));
  await expect(dialog).toHaveAttribute('aria-modal', 'true');
  return dialog;
}

async function dismiss(page: Page, opener: string) {
  await page.keyboard.press('Escape');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(button(page, opener)).toBeFocused();
}

async function workflows(page: Page) {
  const policy = page.getByRole('region', { name: 'Local GitHub Actions builders' });
  await expect(policy.getByRole('status')).toHaveText('Local builders enabled · 1 of 2 Macs included.');
  await expect(policy.getByRole('link', { name: 'Manage machines' })).toHaveAttribute('href', /\/settings$/);
  const runLabel = 'CI #' + String(899);
  const rerun = 'Re-run failed jobs of ' + runLabel;
  const retry = await openDialog(page, rerun, 'Re-run failed jobs');
  await expect(retry).toContainText(runLabel);
  await expect(retry).toContainText('Commit ' + 'a'.repeat(40));
  await expect(retry).toContainText('Branch main');
  await capture(page, 'failed-jobs-review');
  await dismiss(page, rerun);
  const dialog = await openDialog(page, 'Run workflow');
  const workflow = dialog.getByRole('combobox', { name: 'Workflow' });
  const branch = dialog.getByRole('textbox', { name: 'Branch' });
  const run = button(dialog, 'Run workflow');
  await expect(workflow).toHaveValue('w1');
  await expect(branch).toHaveValue('main');
  await expect(dialog).toContainText('repository’s secrets');
  await workflow.selectOption({ label: 'Deploy (.github/workflows/deploy.yml)' });
  await branch.fill('   ');
  await expect(run).toBeDisabled();
  await branch.fill('release-preview');
  await expect(run).toBeEnabled();
  await expect(workflow).toHaveValue('w2');
  if (page.viewportSize()?.width === 390) {
    const label = dialog.locator('.workflow .selected');
    await expect(label).toBeVisible();
    await expect(label).toHaveText('Deploy (.github/workflows/deploy.yml)');
    expect(await label.evaluate(node => node.scrollWidth <= node.clientWidth && node.scrollHeight <= node.clientHeight)).toBe(true);
  }
  await capture(page, 'dispatch-preview');
  await dismiss(page, 'Run workflow');
  const fresh = await openDialog(page, 'Run workflow');
  await expect(fresh.getByRole('combobox')).toHaveValue('w1');
  await expect(fresh.getByRole('textbox')).toHaveValue('main');
  await button(fresh, 'Cancel').tap();
  await expect(fresh).toHaveCount(0);
}

async function forkMerge(page: Page) {
  const select = (number: number) => page.getByRole('checkbox', { name: 'Select #' + String(number) + ' to merge' });
  await expect(select(12)).toBeEnabled();
  await expect(select(11)).toBeDisabled();
  await expect(select(10)).toBeDisabled();
  const dialog = await openDialog(page, 'Merge #10');
  await expect(dialog).toContainText('feature-10 at 0000000');
  const merge = button(dialog, 'Merge');
  const method = dialog.getByRole('combobox', { name: 'Method' });
  await expect(method.getByRole('option')).toHaveText(['Merge commit', 'Squash and merge']);
  await method.selectOption('SQUASH');
  const fork = dialog.getByRole('textbox', { name: /Type stranger\/acme-site to merge/ });
  await fork.fill('acme/acme-site');
  await expect(merge).toBeDisabled();
  await capture(page, 'fork-mismatch');
  await fork.fill('stranger/acme-site');
  await expect(merge).toBeEnabled();
  await expect(method).toHaveValue('SQUASH');
  await dismiss(page, 'Merge #10');
  const unstable = await openDialog(page, 'Merge #11');
  await expect(unstable).toContainText('An optional check failed.');
  await expect(unstable.getByRole('textbox')).toHaveCount(0);
  await expect(unstable.getByRole('combobox')).toHaveValue('MERGE');
  await capture(page, 'unstable-warning');
  await dismiss(page, 'Merge #11');
}

async function issues(page: Page) {
  const issue = button(page, 'Issue 5');
  await issue.tap();
  await expect(issue).toHaveAttribute('aria-expanded', 'true');
  await expect(page.getByText('<b>Logs</b> do not scroll', { exact: true })).toBeVisible();
  const comments = page.getByRole('list', { name: 'Comments' });
  await expect(comments).toContainText('Seen on **Safari**');
  const reply = page.getByRole('textbox', { name: 'Comment' });
  await reply.fill('   ');
  await expect(button(page, 'Comment')).toBeDisabled();
  await reply.fill('Still reproducible');
  await expect(button(page, 'Comment')).toBeEnabled();
  await comments.evaluate(node => node.scrollIntoView({ block: 'center', behavior: 'instant' }));
  await capture(page, 'issue-comment');
  const dialog = await openDialog(page, 'New issue');
  const title = dialog.getByRole('textbox', { name: /^Title/ });
  const create = button(dialog, 'Create issue');
  await title.fill('  ');
  await expect(create).toBeDisabled();
  await title.fill('Timeline keyboard navigation');
  await dialog.getByRole('textbox', { name: 'Description' }).fill('Tab through the history.');
  await expect(create).toBeEnabled();
  await capture(page, 'new-issue');
  await dismiss(page, 'New issue');
  await expect(reply).toHaveValue('Still reproducible');
  const filter = page.getByRole('radiogroup', { name: 'Issues to show' });
  await filter.getByRole('radio', { name: 'Open' }).press('ArrowRight');
  await expect(filter.getByRole('radio', { name: 'Closed' })).toBeChecked();
  await expect(button(page, 'Issue 3')).toBeVisible();
  await expect(issue).toHaveCount(0);
}

async function branchFiles(page: Page) {
  const code = page.getByRole('region', { name: 'Code', exact: true });
  const branch = code.getByRole('combobox', { name: 'Branch' });
  await expect(branch).toHaveValue('main');
  await button(code, 'src').tap();
  await button(code, 'main.ts').tap();
  const text = code.getByRole('list', { name: 'Text of main.ts' });
  await expect(text).toHaveText('export const answer = 42;');
  await expect(code.getByText(/^1 line ·/)).toBeVisible();
  await capture(page, 'main-file');
  await branch.selectOption('feature-12');
  await expect(branch).toHaveValue('feature-12');
  await expect(text).toHaveCount(0);
  await button(code, 'logo.png').tap();
  await expect(code.getByText('Not a text file', { exact: true })).toBeVisible();
  await expect(code.getByRole('list', { name: /^Text of/ })).toHaveCount(0);
  await capture(page, 'feature-binary');
}

for (const width of [390, 1280]) {
  for (const theme of ['dark', 'light']) {
    test.describe('Project forge ' + theme + ' at ' + String(width), () => {
      test.use({ viewport: { width, height: 844 }, hasTouch: true, reducedMotion: 'reduce' });

      test('DS-11: paused access prevents reading the work lists and builder policy', async ({ page }) => {
        const project = await openProject(page, theme, 'work', true);
        await expect(page.getByText('Account paused', { exact: true })).toBeVisible();
        await expect(page.getByText('Resume its account in Settings, Integrations.')).toBeVisible();
        await expect(button(page, 'Run workflow')).toHaveCount(0);
        await capture(page, 'paused');
        expect(project.calls.map(call => call.name)).toEqual(['ProjectAccess']);
        project.check();
      });

      test('DS-11: review the exact failed run and discard workflow dispatch changes', async ({ page }) => {
        const project = await openProject(page, theme, 'work');
        await workflows(page);
        project.check();
      });

      test('DS-11: distinguish a fork confirmation from an unstable pull request', async ({ page }) => {
        const project = await openProject(page, theme, 'work');
        await forkMerge(page);
        project.check();
      });

      test('DS-11: keep an unsent comment when cancelling a new issue and show closed issues', async ({ page }) => {
        const project = await openProject(page, theme, 'work');
        await issues(page);
        project.check();
      });

      test('DS-11: changing branches leaves the nested file and reads the new root', async ({ page }) => {
        const project = await openProject(page, theme, 'code');
        await branchFiles(page);
        expect(project.calls.filter(call => call.name === 'ForgeCodeFile').map(call => call.variables)).toEqual([
          { repository: 'r1', ref: 'main', path: 'src/main.ts' },
          { repository: 'r1', ref: 'feature-12', path: 'logo.png' },
        ]);
        project.check();
      });
    });
  }
}
