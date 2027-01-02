import { expect, type Page } from '@playwright/test';
import { HUB_ORIGIN } from '../../synthetic/access';
import { installSyntheticHub } from '../../synthetic/synthetic-hub';
import { installCodeAnswers } from '../code-phone/answers';
import { installDesktopShell } from '../threads/desktop-shell';
import { EVERY_STATE } from '../threads/scenario';

// The ways to the account menu of Code (IT-12), with a hub of sample answers. Each name is invented.

const LATER = new Date(Date.now() + 3_600_000).toISOString();
const HUB_PLACE = { anyDevice: false, deviceId: null, folder: null };

export function bot(change: Record<string, unknown>): Record<string, unknown> {
  return {
    id: 'bot-1', name: 'triage', handle: '@anima-triage', program: 'codex', projectId: 'p1', repositoryId: 'r1', place: HUB_PLACE, hubAccount: null, localModel: null,
    instructions: 'Read the new issues and label them.', schedule: { time: '09:00', days: ['MONDAY', 'TUESDAY', 'WEDNESDAY', 'THURSDAY', 'FRIDAY'], everyHours: null, timeZone: 'UTC' },
    events: ['MENTION', 'ISSUE_OPENED'], askers: [{ account: '1001', login: 'octo' }], workers: 2, workerCaution: 16, state: 'ACTIVE', reason: null, reasonUntil: null,
    pauseCause: null, pauseReason: null, nextAt: LATER, upcoming: [LATER], activeRun: null, activeDevice: null, activeWorkers: 0, skippedWhilePaused: 0,
    terms: { confirmedAt: '2026-12-01T08:00:00Z', revision: 3, program: 'codex', place: HUB_PLACE }, hubLoadWarning: false, revision: 3,
    createdAt: '2026-12-01T08:00:00Z', changedAt: '2026-12-01T08:00:00Z', ...change,
  };
}

const DEVICES = { edges: [{ node: { id: 'dev-1', name: 'studio-mac', os: 'MACOS', status: 'UP' } }, { node: { id: 'dev-2', name: 'build-box', os: 'LINUX', status: 'UP' } }] };

export interface Setting { readonly theme: 'dark' | 'light'; readonly bots?: readonly Record<string, unknown>[]; readonly accounts?: readonly Record<string, unknown>[] }

/** Code with these bots and accounts, over a synthetic hub that is there already. */
export async function answerCode(page: Page, { theme, bots = [bot({})], accounts = [] }: Setting): Promise<void> {
  const context = page.context();
  await context.addInitScript((chosen) => { localStorage.setItem('anima.theme', chosen); }, theme);
  await installDesktopShell(context, EVERY_STATE);
  await installCodeAnswers(context);
  const answers: Record<string, unknown> = {
    CodeBots: { bots, devices: DEVICES },
    CodeHubAccounts: { hubAgentAccounts: accounts },
    CodeHubSignIns: { hubAgentSignIns: [{ program: 'claude_code', deviceId: null, copiedAt: '2026-12-31T08:00:00Z' }, { program: 'codex', deviceId: null, copiedAt: '2026-12-31T08:00:00Z' }] },
  };
  await context.route(`${HUB_ORIGIN}/graphql`, async (route) => {
    const body = route.request().postDataJSON() as { query?: string } | null;
    const name = /^\s*(?:query|mutation)\s+(\w+)/.exec(body?.query ?? '')?.[1] ?? '';
    if (answers[name] === undefined) await route.fallback();
    else await route.fulfill({ json: { data: answers[name] } });
  });
}

export async function openCode(page: Page, setting: Setting): Promise<void> {
  const hub = await installSyntheticHub(page.context(), {});
  await answerCode(page, setting);
  await hub.signIn();
  await page.goto(`${HUB_ORIGIN}/code`);
  await expect(page.getByRole('button', { name: 'New bot' }).first()).toBeVisible();
}

async function choose(page: Page, chip: RegExp, option: RegExp): Promise<void> {
  await page.getByRole('button', { name: chip }).click();
  await page.getByRole('option', { name: option }).first().click();
}

/** New bot, filled in as a person would before the account matters. */
export async function newBot(page: Page, phone: boolean, program = /Codex/): Promise<void> {
  await page.getByRole('button', { name: 'New bot' }).click();
  if (!phone) await page.getByRole('menuitem', { name: 'Start from scratch' }).click();
  const sheet = page.getByRole('dialog', { name: 'New bot' });
  await expect(sheet).toBeVisible();
  await sheet.getByLabel('Name', { exact: true }).fill('triage');
  await sheet.getByLabel('What it does').fill('Read the new issues and label them.');
  await choose(page, /^Program:/, program);
  await choose(page, /^(Repository|Project)/, /acme\/anima$|anima/);
}

export async function newSession(page: Page, program: 'Codex' | 'Claude Code' = 'Codex', place?: RegExp): Promise<void> {
  const quick = { timeout: 5000 };
  await page.getByRole('button', { name: 'Start a session' }).click(quick);
  if (program === 'Codex') {
    await page.getByRole('button', { name: 'Claude Code default' }).click(quick);
    await page.getByRole('button', { name: 'Codex', exact: true }).click(quick);
    const model = page.getByRole('dialog', { name: 'Model' });
    await model.getByRole('option').first().click(quick);
    if (await model.isVisible()) await page.keyboard.press('Escape');
  }
  if (place) {
    await page.getByRole('button', { name: /^Runs on:/ }).click(quick);
    await page.getByRole('option', { name: place }).first().click(quick);
    const folder = page.getByRole('option', { name: /anima/ }).first();
    if (await folder.isVisible()) await folder.click(quick);
    return;
  }
  await page.getByRole('button', { name: /^Repository/ }).click(quick);
  await page.getByRole('option').first().click(quick);
}

export async function openBot(page: Page, phone: boolean): Promise<void> {
  await (phone ? page.getByRole('list', { name: 'Bots' }) : page).getByRole('button', { name: /triage/ }).first().click();
  await expect(phone ? page.getByRole('dialog', { name: 'triage' }) : page.getByRole('article', { name: 'triage' })).toBeVisible();
}

export async function phoneHub(page: Page): Promise<void> {
  await page.goto(`${HUB_ORIGIN}/code?new`);
  await page.getByRole('button', { name: 'Choose project' }).click();
  await page.getByText('Run on the hub', { exact: true }).click();
  await expect(page.getByText('Ready · 2 of 2 slots free')).toBeVisible();
  await page.getByRole('button', { name: 'Codex', exact: true }).click();
  await page.getByRole('combobox', { name: 'Repository', exact: true }).selectOption({ index: 1 });
}
