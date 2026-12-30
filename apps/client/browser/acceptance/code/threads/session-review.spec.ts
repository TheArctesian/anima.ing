import type { Locator, Page } from '@playwright/test';
import { onOperations } from '../../../gallery/steps';
import { installDesktopShell } from '../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../gallery/threads/scenario';
import { expect, test } from '../../../test-hub';

test.use({ signedIn: true, reducedMotion: 'reduce', viewport: { width: 1280, height: 800 } });

const reference = {
  deviceId: 'dev-1', repository: 'github.com/acme/web', listed: true,
  startedAt: '2026-12-08T07:00:00Z', activityAt: '2026-12-08T07:50:00Z',
};
const saved = {
  ...reference, id: 'ref-1', sessionId: 's-1', title: 'Review login',
  program: 'codex', localModel: '@ollama/demo:7b', importedAt: '2026-12-08T07:55:00Z',
};
const available = {
  ...reference, id: 'ref-2', sessionId: 's-2', title: 'Check navigation',
  program: 'claude_code', localModel: null, importedAt: null,
};
const devices = { edges: [{ node: { id: saved.deviceId, name: 'studio-mac', os: 'MACOS', status: 'UP' } }] };

async function sessions(page: Page) {
  const reads: unknown[] = [];
  await onOperations(page, ['CodeSessionReferences'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { imported: boolean } };
    const nodes = [variables.imported ? saved : available];
    const agentSessionReferences = { nodes, pageInfo: { hasNextPage: false, endCursor: null } };
    return route.fulfill({ json: { data: { agentSessionReferences, devices } } });
  });
  await onOperations(page, ['CodeSessionStartChoices'], route => {
    const agentThreadStartTargets = ['/work/web', '/archive/web'].map(folder => ({
      device: saved.deviceId, program: saved.program, project: saved.repository, folder, expiresAt: '2099-01-01T00:00:00Z',
    }));
    return route.fulfill({ json: { data: { agentThreadStartTargets, devices, projects: { edges: [] } } } });
  });
  await onOperations(page, ['CodeSessionContent'], route => {
    const { variables } = route.request().postDataJSON() as { variables: { id: string; after: string | null } };
    reads.push(variables);
    const question = { sequence: '1', content: { change: 'prompt', text: 'Where is the login form?' } };
    const answer = { sequence: '2', content: { change: 'said', event: { kind: 'message', text: 'In the account page.' } } };
    const more = variables.after === null;
    const agentSessionContent = { reference: saved, state: 'READ', more, entries: more ? [question] : [question, answer] };
    return route.fulfill({ json: { data: { agentSessionContent } } });
  });
  return reads;
}

async function capture(target: Locator, name: string) {
  await target.page().evaluate(() => document.fonts.ready);
  await expect(target).toBeInViewport({ ratio: 1 });
  await target.page().screenshot({ path: test.info().outputPath(name + '.png'), animations: 'disabled', scale: 'css' });
}

async function previewPlaces(page: Page) {
  const place = page.getByRole('button', { name: 'Runs on: Any device' });
  await place.press('ArrowDown');
  const list = page.getByRole('listbox', { name: 'Runs on' });
  const chosen = list.getByRole('option', { name: /^Any device/, selected: true });
  await expect(chosen).toBeFocused();
  // The node only offers Codex folders. The new session still uses the Claude Code default.
  await expect(list.getByRole('option', { name: /studio-mac.*No folder/ })).toBeDisabled();
  await page.keyboard.press('End');
  await expect(list.getByRole('option', { name: 'The hub', exact: true })).toBeFocused();
  await expect(chosen).toBeVisible();
  await capture(list, 'places');
  await page.keyboard.press('Escape');
  await expect(list).toBeHidden();
  await expect(place).toBeFocused();
  await expect(place).toHaveAttribute('aria-expanded', 'false');
}

async function solidDialog(dialog: Locator) {
  await expect(dialog).toHaveCSS('opacity', '1');
  const layer = dialog.locator(':scope > .glass-layer[data-solid]');
  await expect(layer).toHaveCSS('opacity', '1');
  await expect(layer).toHaveCSS('background-image', 'none');
  await expect.poll(() => layer.evaluate(node => {
    const probe = document.createElement('span');
    probe.hidden = true;
    probe.style.backgroundColor = 'var(--surface-overlay)';
    node.append(probe);
    const expected = getComputedStyle(probe).backgroundColor;
    probe.remove();
    return getComputedStyle(node).backgroundColor === expected;
  })).toBe(true);
}

async function previewImport(page: Page) {
  const opener = page.getByRole('button', { name: 'Import a session of a computer' });
  await opener.press('Enter');
  const dialog = page.getByRole('dialog', { name: 'Import a session' });
  await solidDialog(dialog);
  await expect(dialog).toContainText('the content stays on the computer');
  await expect(dialog).not.toContainText(saved.title);
  const group = dialog.getByRole('region', { name: 'studio-mac' });
  const action = group.getByRole('button', { name: 'Import Check navigation' });
  await expect(action).toBeEnabled();
  await capture(action, 'available');
  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();
  await expect(opener).toBeFocused();
}

async function reviewFolders(dialog: Locator, tab: string) {
  const region = dialog.getByRole('region', { name: 'Resume local session' });
  await expect(region).toContainText('@ollama/demo:7b · Ask mode');
  const folder = region.getByRole('combobox', { name: 'Original project folder' });
  const prompt = region.getByRole('textbox', { name: 'Next prompt' });
  const resume = region.getByRole('button', { name: 'Resume session' });
  await expect(folder.getByRole('option', { includeHidden: true })).toHaveCount(3);
  await expect(folder).toHaveValue('');
  await expect(folder).toBeInViewport({ ratio: 1 });
  expect(await folder.evaluate(node => {
    const { x, y, width, height } = node.getBoundingClientRect();
    return width >= 44 && height >= 44 && node.contains(document.elementFromPoint(x + width / 2, y + height / 2));
  })).toBe(true);
  await prompt.fill('Explain the validation.');
  await expect(resume).toBeDisabled();
  await capture(region, 'folder-required');
  await folder.selectOption('/work/web');
  await expect(folder).toHaveValue('/work/web');
  await expect(resume).toBeEnabled();
  await prompt.press(tab);
  await expect(resume).toBeFocused();
  await capture(resume, 'ready');
  await prompt.focus();
  await folder.selectOption('');
  await expect(resume).toBeDisabled();
  await expect(prompt).toHaveValue('Explain the validation.');
}

async function readSession(page: Page, tab: string) {
  const row = page.getByRole('button', { name: /Review login.*studio-mac/ });
  await row.press('Enter');
  const dialog = page.getByRole('dialog', { name: saved.title, exact: true });
  await solidDialog(dialog);
  await expect(dialog).toContainText('Codex on studio-mac · github.com/acme/web');
  const transcript = dialog.getByRole('list', { name: 'Content of the session' });
  const messages = transcript.getByRole('listitem');
  await expect(messages).toHaveCount(1);
  await expect(messages.first()).toContainText('Where is the login form?');
  const more = dialog.getByRole('button', { name: 'Read more' });
  await more.press('Enter');
  await expect(more).toHaveCount(0);
  await expect(messages).toHaveCount(2);
  await expect(messages.last()).toContainText('In the account page.');
  await reviewFolders(dialog, tab);
  await page.keyboard.press('Escape');
  await expect(dialog).toBeHidden();
  await expect(row).toBeFocused();
}

for (const theme of ['dark', 'light'] as const) {
  test('DS-10: review imported local session folders without leaving the new session draft in ' + theme,
    async ({ page, context, browserName, hub, watch }) => {
      await installDesktopShell(context, EVERY_STATE);
      const reads = await sessions(page);
      await page.addInitScript(value => localStorage.setItem('anima.theme', value), theme);
      await page.goto('/code');
      await page.mouse.move(1, 1);
      const start = page.getByRole('button', { name: 'Start a session', exact: true });
      await start.press('Enter');
      await expect(start).toHaveAttribute('aria-pressed', 'true');
      await expect(page.getByRole('heading', { name: 'What should we build on Any device?' })).toBeVisible();
      const composer = page.getByRole('form', { name: 'Composer', exact: true });
      const message = composer.getByRole('textbox');
      await message.focus();
      await page.keyboard.type('Check the launch notes.');
      const warning = page.getByRole('button', { name: 'A session on the hub can make the hub slow.' });
      await warning.press('Enter');
      await expect(warning).toHaveAttribute('aria-expanded', 'true');
      const consent = page.getByRole('checkbox', { name: 'I understand' });
      await expect(consent).toHaveAccessibleDescription(/uses the processor and the memory of the hub/);
      await expect(consent).not.toBeChecked();
      await previewPlaces(page);
      await previewImport(page);
      await readSession(page, browserName === 'webkit' && process.platform === 'darwin' ? 'Alt+Tab' : 'Tab');
      expect(reads).toEqual([{ id: saved.id, after: null }, { id: saved.id, after: '1' }]);
      await expect(message).toHaveText('Check the launch notes.');
      await expect(consent).not.toBeChecked();
      await expect(warning).toHaveAttribute('aria-expanded', 'true');
      await capture(composer, 'unsent');
      for (const operation of ['CodeSessionStart', 'CodeSessionImport', 'CodeSessionForget']) {
        expect(hub.recording.where({ operation })).toHaveLength(0);
      }
      expect(hub.recording.foreignRequests).toBe(0);
      expect(watch.pageErrors).toEqual([]);
    });
}
