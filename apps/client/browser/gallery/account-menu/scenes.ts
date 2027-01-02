import type { Page } from '@playwright/test';
import { bot, newBot, newSession, openBot, phoneHub } from './screens';
export interface Scene { readonly name: string; readonly bots?: readonly Record<string, unknown>[]; readonly accounts?: readonly Record<string, unknown>[]; readonly desktop?: (page: Page) => Promise<void>; readonly phone?: (page: Page) => Promise<void> }
const ago = (minutes: number) => new Date(Date.now() - minutes * 60_000).toISOString();
const account = (id: string, label: string, change: Record<string, unknown> = {}) => ({ id, program: 'codex', label, kind: 'HUB_SIGN_IN', deviceId: null, isDefault: false, state: 'WORKING', failure: null, lastWorkedAt: ago(5), lastFailedAt: null, testing: false, addedAt: ago(9000), signedInAt: ago(9000), bots: [], ...change });
const WORK = account('w', 'Work', { isDefault: true });
const PERSONAL = account('p', 'Personal', { state: 'NOT_USED', lastWorkedAt: null });
const CLAUDE = [account('c', 'Company', { program: 'claude_code', isDefault: true, lastWorkedAt: ago(70) }), account('v', 'Private', { program: 'claude_code', lastWorkedAt: ago(4400) })];
const TWO = [WORK, PERSONAL, ...CLAUDE];
const bad = { state: 'NEEDS_SIGN_IN', failure: 'REFUSED' };
export const EVERY = [...TWO, account('k', 'Team key', { kind: 'API_KEY' }), account('l', 'Client', { ...bad, lastFailedAt: ago(125) }), account('m', 'Lab key', { ...bad, kind: 'API_KEY', lastFailedAt: ago(2900) }), account('n', 'studio-mac', { kind: 'COMPUTER_COPY', deviceId: 'dev-1', state: 'NEEDS_SIGN_IN', failure: 'COMPUTER_SIGNED_OUT' })];
const REFUSED = [{ ...WORK, ...bad, lastFailedAt: ago(125) }, PERSONAL];
const ONE = [WORK];
const quick = { timeout: 5000 };
const chip = (page: Page) => page.getByRole('button', { name: /^(Account:|Choose an account)/ }).last();
const open = async (page: Page) => { await chip(page).click(quick); };
const pick = async (page: Page, name: RegExp) => { await open(page); await page.getByRole('option', { name }).click(quick); };
const both = (run: (page: Page, phone: boolean) => Promise<void>) => ({ desktop: (page: Page) => run(page, false), phone: (page: Page) => run(page, true) });
const start = async (page: Page, phone: boolean) => { await (phone ? phoneHub(page) : newSession(page)); };
export const SCENES: readonly Scene[] = [
  { name: '01-new-bot-one-account', accounts: ONE, ...both(newBot) },
  { name: '02-new-bot-two-accounts', accounts: TWO, ...both(async (page, phone) => { await newBot(page, phone); await open(page); }) },
  { name: '03-new-bot-every-state', accounts: EVERY, ...both(async (page, phone) => { await newBot(page, phone); await open(page); }) },
  { name: '04-new-bot-change-the-key', accounts: EVERY, ...both(async (page, phone) => { await newBot(page, phone); await open(page); await page.getByRole('button', { name: 'Change the key: Lab key' }).click(quick); }) },
  { name: '04b-new-bot-sign-in-again', accounts: EVERY, ...both(async (page, phone) => { await newBot(page, phone); await open(page); await page.getByRole('button', { name: 'Sign in again: Client' }).click(quick); }) },
  { name: '05-new-bot-default-refused', accounts: REFUSED, ...both(newBot) },
  { name: '06-new-bot-other-agent', accounts: TWO, ...both(async (page, phone) => { await newBot(page, phone, /Claude Code/); await open(page); }) },
  { name: '11-new-session-one-account', accounts: ONE, ...both(start) },
  { name: '12-new-session-two-accounts', accounts: TWO, ...both(async (page, phone) => { await start(page, phone); await open(page); }) },
  { name: '13-new-session-every-state', accounts: EVERY, ...both(async (page, phone) => { await start(page, phone); await open(page); }) },
  { name: '14-new-session-other-account', accounts: TWO, ...both(async (page, phone) => {
    await start(page, phone); await pick(page, /Personal/);
    if (phone) { await page.getByLabel(/uses the processor and the memory/).check(); await page.getByRole('button', { name: /Use hub/ }).click(); }
  }) },
  { name: '16-new-session-default-refused', accounts: REFUSED, ...both(start) },
  { name: '17-new-session-on-a-computer', accounts: TWO, desktop: (page) => newSession(page, 'Claude Code', /studio-mac/) },
  { name: '18-new-session-api-key-only', accounts: [account('k', 'Team key', { kind: 'API_KEY', isDefault: true })], ...both(start) },
  { name: '20-bot-one-account', accounts: ONE, ...both(openBot) },
  { name: '21-bot-account', accounts: TWO, ...both(openBot) },
  { name: '22-bot-change-account', accounts: EVERY, ...both(async (page, phone) => { await openBot(page, phone); if (phone) await page.getByRole('button', { name: 'Edit bot' }).click(); await open(page); }) },
  { name: '23-bot-after-the-change', accounts: TWO, bots: [bot({ hubAccount: 'p', terms: null, state: 'WAITING', reason: 'TERMS_NOT_CONFIRMED' })], ...both(openBot) },
  { name: '24-bot-account-removed', accounts: TWO, bots: [bot({ hubAccount: 'gone', state: 'BROKEN', reason: 'HUB_SIGN_IN_MISSING' })], ...both(openBot) },
];
