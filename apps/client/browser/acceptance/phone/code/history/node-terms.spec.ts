import type { Page } from '@playwright/test';
import { expect, test } from '../../../../test-hub';
import { installDesktopShell } from '../../../../gallery/threads/desktop-shell';
import { EVERY_STATE } from '../../../../gallery/threads/scenario';
import { installCodeAnswers } from '../../../../gallery/code-phone/answers';
import { expectPhoneFrame, IPHONE } from '../../../../gallery/code-phone/phone-frame';
import { HUB_ORIGIN } from '../../../../synthetic/access';

test.use({ userAgent: IPHONE, hasTouch: true, signedIn: true, reducedMotion: 'reduce', viewport: { width: 390, height: 844 } });
const first = { request: '0190a000-0000-7000-8002-000000000099', program: 'claude_code', pending: false };
const second = { ...first, request: '0190a000-0000-7000-8002-000000000098', program: 'codex' };
const prompt = 'Review this session only';

async function workspace(page: Page, fresh: boolean) {
  await installDesktopShell(page.context(), EVERY_STATE);
  await installCodeAnswers(page.context());
  const row = { workspace: '0190a000-0000-7000-8002-000000000003', generation: 1, ready: true, enabled: true };
  const terms = {
    program: fresh ? 'codex' : first.program, vendor: fresh ? 'OpenAI' : 'Anthropic', verdict: 'restricted', checkedOn: '2026-11-29',
    url: HUB_ORIGIN + '/synthetic-terms', revision: 'phone-fixture', confirmedAt: null as string | null,
  };
  const submissions: unknown[] = [];
  let upload = '';
  const answers: string[] = [];
  let device = '';
  let session: typeof first | null = fresh ? null : first;
  await page.route(HUB_ORIGIN + '/graphql', async route => {
    const { query, variables } = route.request().postDataJSON() as {
      query: string; variables: { device: string; request: string; input: { answer: string; action: { call: string }; request: string } };
    };
    if (query.includes('CodeNodeWorkspaces')) {
      device = variables.device;
      return route.fulfill({ json: { data: { managedCodeWorkspaces: [{ ...row, session }] } } });
    }
    if (query.includes('CodeNodeReceipt')) {
      const result = variables.request === upload ? { outcome: 'attached', id: first.request, received: 11 } : null;
      const receipt = { ...row, device, request: variables.request, state: 'completed', result };
      return route.fulfill({ json: { data: { managedCodeCommand: receipt } } });
    }
    if (query.includes('AgentTermsOnDevice')) {
      return route.fulfill({ json: { data: { agentTerms: [terms], device: { name: 'build-box' } } } });
    }
    if (query.includes('AgentTermsAnswer')) {
      answers.push(variables.input.answer);
      if (variables.input.answer === 'confirm') terms.confirmedAt = '2026-12-27T10:00:00Z';
      return route.fulfill({ json: { data: { answerAgentTerms: terms } } });
    }
    if (query.includes('CodeNodeSubmit')) {
      if (variables.input.action.call === 'attach') upload = variables.input.request;
      submissions.push(variables.input.action);
      return route.fulfill({ json: { data: { queueManagedCodeCommand: variables.input.request } } });
    }
    return route.fallback();
  });
  return { submissions, answers, switchTo: async (next: typeof session | null) => {
    session = next;
    await page.evaluate(() => window.dispatchEvent(new Event('online')));
  } };
}

async function openDraft(page: Page, attach = false, fresh = false) {
  const state = await workspace(page, fresh);
  await page.goto('/code?new');
  await page.getByRole('button', { name: 'History', exact: true }).tap();
  await page.getByRole('button', { name: 'Code on a node' }).tap();
  await expectPhoneFrame(page);
  const node = page.getByRole('region', { name: 'Code on a node' });
  const field = node.getByRole('textbox', { name: fresh ? 'Describe the coding task' : 'Message the agent' });
  await field.fill(prompt);
  if (attach) {
    await node.getByRole('button', { name: 'Add attachment' }).tap();
    const picker = page.waitForEvent('filechooser');
    await node.getByRole('button', { name: 'Files', exact: true }).tap();
    await (await picker).setFiles({ name: 'review.txt', mimeType: 'text/plain', buffer: Buffer.from('Review only') });
    await expect(node.getByRole('button', { name: 'Remove review.txt' })).toBeVisible();
  }
  const send = node.getByRole('button', { name: fresh ? 'Start' : 'Send', exact: true });
  await send.tap();
  const dialog = page.getByRole('dialog', { name: fresh ? /Codex.*build-box/ : /Claude.*build-box/ });
  await expect.poll(async () => state.submissions.length ? state.submissions : dialog.isVisible()).toBe(true);
  expect(state.submissions).toEqual([]);
  return { ...state, field, node, send, dialog };
}

for (const next of [second, null]) {
  test('keep the original draft when the session ' + (next ? 'changes' : 'ends') + ' during confirmation', async ({ page, watch }) => {
    const { switchTo, submissions, answers, node, field, dialog } = await openDraft(page);
    await switchTo(next);
    // The modal makes the page inert. Wait for the updated workspace underneath it.
    if (next) await expect(node.getByText('Codex', { exact: true }).filter({ visible: true })).toBeVisible();
    else await expect(node.locator('textarea')).toHaveAttribute('aria-label', 'Describe the coding task');
    await dialog.getByRole('button', { name: 'Confirm', exact: true }).tap();
    await expect(dialog).toBeHidden();
    const alert = node.getByRole('alert');
    await expect.poll(async () => submissions.length ? submissions : alert.textContent({ timeout: 1000 }).catch(() => '')).toEqual(expect.stringContaining('Nothing was sent'));
    expect(answers).toEqual(['confirm']);
    expect(submissions).toEqual([]);
    await switchTo(first);
    await expect(field).toHaveValue(prompt);
    expect(watch.pageErrors).toEqual([]);
  });
}

test('retain a declined draft and send it once after confirming the same session', async ({ page, watch }, info) => {
  const { field, send, dialog, node, answers, submissions } = await openDraft(page);
  await dialog.getByRole('button', { name: 'Not now' }).tap();
  await expect(node.getByRole('alert')).toContainText('Nothing was sent');
  await expect(field).toHaveValue(prompt);
  await expect(field).toBeEditable();
  expect(submissions).toEqual([]);
  await page.screenshot({ path: info.outputPath('declined.png'), animations: 'disabled', scale: 'css' });
  await send.tap();
  await dialog.getByRole('button', { name: 'Confirm', exact: true }).tap();
  await expect(field).toHaveValue('');
  expect(submissions).toEqual([expect.objectContaining({ call: 'send', thread: first.request, text: prompt })]);
  expect(answers).toEqual(['not_now', 'confirm']);
  expect(watch.pageErrors).toEqual([]);
});

for (const fresh of [false, true]) {
  test('declining the ' + (fresh ? 'new' : 'resumed') + ' agent leaves attachments local and editable', async ({ page, watch }) => {
    const { dialog, node, field, answers, submissions } = await openDraft(page, true, fresh);
    await dialog.getByRole('button', { name: 'Not now' }).tap();
    await expect(node.getByRole('alert')).toContainText('Nothing was sent');
    await expect(field).toHaveValue(prompt);
    const remove = node.getByRole('button', { name: 'Remove review.txt' });
    await remove.tap();
    await expect(remove).toHaveCount(0);
    expect(answers).toEqual(['not_now']);
    expect(submissions).toEqual([]);
    expect(watch.pageErrors).toEqual([]);
  });
}

test('confirm before transferring a new draft and start once with the uploaded file', async ({ page, watch }) => {
  const { dialog, answers, submissions } = await openDraft(page, true, true);
  await dialog.getByRole('button', { name: 'Confirm', exact: true }).tap();
  await expect.poll(() => submissions.length).toBe(2);
  const draft = (submissions[0] as { thread: string }).thread;
  expect(draft).toBeTruthy();
  expect(submissions).toEqual([
    expect.objectContaining({ call: 'attach', name: 'review.txt', draft: true }),
    expect.objectContaining({ call: 'start', program: 'codex', prompt, draft, attachments: [first.request] }),
  ]);
  expect(answers).toEqual(['confirm']);
  expect(watch.pageErrors).toEqual([]);
});
