import type { Page } from '@playwright/test';
import { IPHONE, expectPhoneFrame } from '../../gallery/code-phone/phone-frame';
import { onOperations, section } from '../../gallery/steps';
import { HUB_ORIGIN } from '../../synthetic/access';
import type { SyntheticHub } from '../../synthetic/synthetic-hub';
import { expect, test } from '../../test-hub';

test.use({ signedIn: true });

const at = '2026-12-20T09:14:00Z';
const url = 'https://claude.com/cai/oauth/authorize?redirect_uri=https://platform.claude.com/oauth/code/callback';
const runner = {
  state: 'READY', version: '0.9.0', slots: 2, activeRuns: 0, programs: [{ program: 'claude_code', installed: true, version: '1.2.3' }],
  memoryMib: 8192, processors: 4, seenAt: at, egress: 'RESTRICTED',
};

// This hub is older than the accounts of an agent, so the page keeps its one sign-in for each program (IT-10).
const OLDER = { data: null, errors: [{ message: 'Unknown field "hubAgentAccounts" on type "Query".' }] };

async function openAgent(page: Page) {
  await page.context().route('https://claude.com/**', route => route.fulfill({ contentType: 'text/html', body: '<h1>Vendor</h1>' }));
  const replies: unknown[] = [];
  const answers: Record<string, object> = {
    CodeHubSignIns: { hubAgentSignIns: [] },
    CodeSignInSources: { agentSignInSources: [] },
    CodeHubRunner: { hubRunner: runner },
    CodeHubSignInReply: { replyHubAgentSignIn: true },
  };
  await onOperations(page, ['CodeHubAccounts'], (route) => route.fulfill({ json: OLDER }));
  await onOperations(page, Object.keys(answers), async route => {
    const { query, variables } = route.request().postDataJSON() as { query: string; variables: unknown };
    const name = /^\s*(?:query|mutation)\s+(\w+)/.exec(query)?.[1] ?? '';
    if (name === 'CodeHubSignInReply') replies.push(variables);
    await route.fulfill({ json: { data: answers[name] } });
  });
  await page.goto(HUB_ORIGIN + '/settings?integration=agent-claude_code#settings-integrations');
  const detail = section(page, 'Claude Code');
  const start = detail.getByRole('button', { name: 'Sign in with Anthropic', exact: true });
  const finish = detail.getByRole('button', { name: 'Finish sign-in' });
  const input = detail.getByLabel('Approve it at Anthropic, then paste the code here');
  const link = detail.getByRole('link', { name: 'Open the page again' });
  await expect(detail.getByText('The runner of the hub is ready')).toBeVisible();
  await expect(detail.getByText(/Claude Code: Installed, version 1.2.3 · 4 processors, 8192 MiB/)).toBeVisible();
  return { detail, start, finish, input, link, replies };
}

function step(hub: SyntheticHub, state: string, session: string) {
  return hub.push('CodeHubSignIn', { hubAgentSignIn: { session, state, url: state === 'CHALLENGE' ? url : null, code: null, expiresAt: null } });
}

test.describe('DS-10: hub runner sign-in on a compact phone', () => {
  test.use({ userAgent: IPHONE, hasTouch: true, reducedMotion: 'reduce', viewport: { width: 320, height: 640 } });

  test('a replacement challenge after expiry requires a fresh code', async ({ page, hub }, info) => {
    const { detail, start, finish, input, link, replies } = await openAgent(page);
    const capture = (name: string) => page.screenshot({ path: info.outputPath(name), animations: 'disabled', scale: 'css' });
    await expectPhoneFrame(page);
    await start.tap();
    await expect.poll(() => step(hub, 'CHALLENGE', 'expired')).toBe(1);
    await expect(link).toHaveAttribute('href', url);
    await expect(input).toHaveAttribute('type', 'password');
    await input.fill('demo-old');
    await expect(finish).toHaveAttribute('aria-disabled', 'false');
    await expect(input).toBeFocused();
    const bar = page.getByRole('navigation', { name: 'Main', exact: true });
    const top = await bar.evaluate(el => el.getBoundingClientRect().top);
    expect(await input.evaluate(el => el.getBoundingClientRect().bottom)).toBeLessThan(top);
    await capture('challenge.png');
    expect(step(hub, 'EXPIRED', 'expired')).toBe(1);
    await expect(detail.getByText('The sign-in ended after 10 minutes. Start it again.')).toBeVisible();
    await expect(input).toHaveCount(0);
    await expect(link).toHaveCount(0);
    await capture('expired.png');
    await start.press('Enter');
    await expect.poll(() => step(hub, 'CHALLENGE', 'fresh')).toBe(1);
    await expect(input).toHaveValue('');
    await expect(finish).toHaveCount(0);
    await input.press('Enter');
    await expect(input).toBeVisible();
    await input.fill('demo-new');
    await input.press('Enter');
    await expect(detail.getByText('Checking with Anthropic…')).toBeVisible();
    await expect.poll(() => replies).toEqual([{ session: 'fresh', code: 'demo-new' }]);
    await detail.getByRole('button', { name: 'Cancel sign-in' }).tap();
    await expect(detail.getByText('Sign-in cancelled.')).toBeVisible();
    await expect(start).toBeVisible();
    await expect.poll(() => step(hub, 'CHECKING', 'fresh')).toBe(0);
    expect(hub.recording.foreignRequests).toBe(0);
  });
});
