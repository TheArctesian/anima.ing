// Run in a terminal on the operator's machine, never on the hub.
import { execFileSync } from 'node:child_process';
import { chmodSync, mkdirSync, rmSync, readFileSync, writeFileSync, existsSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline/promises';
import { setTimeout as sleep } from 'node:timers/promises';
import { chromium } from '@playwright/test';
import { collect, LoginRequired } from './collect.ts';
import { sites, libraryPage, type Provider, type Entry } from './pages.ts';

interface Account {
  id: string;
  provider: Provider;
  state: string;
  nextRun: string;
}
function hub(args: string[], input?: object) {
  return execFileSync('anima', ['library', ...args, '--json', '--no-input'], {
    input: input ? JSON.stringify({ input }) : '',
    encoding: 'utf8',
    stdio: ['pipe', 'pipe', 'pipe'],
    timeout: 60_000,
  });
}
function push({ id, provider }: Account, action: string, rows?: Entry[]) {
  hub(['connection', '-'], { id, provider, action, value: JSON.stringify(rows) });
}
function account(id: string) {
  const result = JSON.parse(hub(['connections'])) as { libraryConnections: Account[] };
  const found = result.libraryConnections.find((a) => a.id === id);
  if (found && (!found.state.startsWith('local-') || !Object.hasOwn(sites, found.provider)))
    throw new Error('Invalid connection');
  return found;
}
async function signIn(page: import('@playwright/test').Page, provider: Provider) {
  await page.goto(sites[provider], { waitUntil: 'domcontentloaded' });
  const prompt = createInterface({ input: process.stdin, output: process.stdout });
  try {
    await prompt.question(
      'Sign in to ' + provider + ' and open the first page of your library in this tab. Press Enter to preview the count. ',
    );
    const url = new URL(page.url());
    if (!libraryPage(provider, url)) throw new LoginRequired();
    const rows = await collect(page, provider, url.origin + url.pathname);
    const ok = await prompt.question(
      'Send ' + String(rows.length) + ' records to the current Anima hub and enable refresh? [y/N] ',
    );
    return ok.trim().toLowerCase() === 'y' ? { rows, start: url.origin + url.pathname } : undefined;
  } finally {
    prompt.close();
  }
}
async function sync(a: Account, profile: string, interactive: boolean) {
  const context = await chromium.launchPersistentContext(profile, { headless: !interactive, acceptDownloads: false });
  try {
    const page = context.pages()[0] ?? (await context.newPage());
    const path = join(profile, 'anima-library');
    const preview = interactive ? await signIn(page, a.provider) : undefined;
    if (interactive && !preview) return false;
    if (preview) writeFileSync(path, preview.start, { mode: 0o600 });
    const rows = preview?.rows ?? (await collect(page, a.provider, readFileSync(path, 'utf8')));
    push(a, 'publish', rows);
    console.log('Refreshed ' + a.provider + ' · ' + String(rows.length) + ' records');
    return true;
  } catch (error) {
    push(a, error instanceof LoginRequired ? 'expired' : 'retry');
    throw error;
  } finally {
    await context.close();
  }
}
function folder(id: string, mode: string) {
  if (
    !id ||
    !/^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/.test(id) ||
    !['--watch', '--once', '--forget', '--login'].includes(mode)
  ) {
    throw new Error('Invalid options');
  }
  return join(homedir(), '.local', 'share', 'anima', 'reading', id);
}
async function tick(id: string, profile: string, mode: string) {
  const a = account(id);
  if (!a) return false;
  const login = ['local-waiting', 'local-expired'].includes(a.state) || !existsSync(join(profile, 'anima-library'));
  if (login && mode === '--once') throw new LoginRequired();
  const interactive = login || mode === '--login';
  const deadline = Date.parse(a.nextRun);
  if (!Number.isFinite(deadline)) throw new Error('Invalid schedule');
  if (interactive || a.state === 'local-queued' || deadline <= Date.now()) {
    return sync(a, profile, interactive);
  }
  return true;
}
async function run(id = '', mode = '--watch') {
  const profile = folder(id, mode);
  if (mode === '--forget') {
    rmSync(profile, { recursive: true, force: true });
    return;
  }
  mkdirSync(profile, { recursive: true, mode: 0o700 });
  chmodSync(profile, 0o700);
  let action = mode;
  for (;;) {
    try {
      if (!(await tick(id, profile, action))) return;
    } catch (error) {
      if (action !== '--watch' || error instanceof LoginRequired || !existsSync(join(profile, 'anima-library'))) throw error;
      console.error('Refresh interrupted. Checking the hub again in five minutes.');
      await sleep(300_000);
      continue;
    }
    if (mode === '--once') return;
    action = '--watch';
    await sleep(60_000);
  }
}
run(process.argv[2], process.argv[3]).catch((error: unknown) => {
  console.error(
    error instanceof LoginRequired
      ? 'Sign in again with --login.'
      : 'Sync stopped. Check the Anima login, browser installation and library page. No credentials or page details are logged.',
  );
  process.exitCode = 1;
});
