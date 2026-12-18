// Run in a terminal on the operator's machine, never on the hub.
import { execFileSync } from 'node:child_process';
import { chmodSync, mkdirSync, rmSync, readFileSync, writeFileSync, existsSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline/promises';
import { setTimeout as sleep } from 'node:timers/promises';
import { audibleLibrary } from './audible.ts';
import { chromium } from '@playwright/test';
import { collect, LoginRequired, EmptyNotebook } from './collect.ts';
import { sites, signInPages, libraryPage, type Provider, type Entry } from './pages.ts';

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
  await page.goto(signInPages[provider], { waitUntil: 'domcontentloaded' });
  const prompt = createInterface({ input: process.stdin, output: process.stdout });
  try {
    await prompt.question(
      'Sign in to ' + provider + ' and open the first page of your library in this tab. Press Enter to preview the count. ',
    );
    const url = new URL(page.url());
    if (!libraryPage(provider, url)) throw new LoginRequired();
    const start = provider === 'Goodreads' ? sites.Goodreads : url.origin + url.pathname;
    const rows = await collect(page, provider, start);
    const ok = await prompt.question(
      'Send ' + String(rows.length) + ' records to the current Anima hub and enable refresh? [y/N] ',
    );
    return ok.trim().toLowerCase() === 'y' ? { rows, start } : undefined;
  } finally {
    prompt.close();
  }
}
async function browserRows(a: Account, profile: string, interactive: boolean, path: string) {
  const context = await chromium.launchPersistentContext(profile, { headless: !interactive, acceptDownloads: false });
  try {
    const page = context.pages()[0] ?? (await context.newPage());
    if (!interactive) return await collect(page, a.provider, readFileSync(path, 'utf8'));
    const preview = await signIn(page, a.provider);
    if (preview) writeFileSync(path, preview.start, { mode: 0o600 });
    return preview?.rows;
  } finally {
    await context.close();
  }
}

async function sync(a: Account, profile: string, interactive: boolean, api?: string) {
  try {
    const path = join(profile, 'anima-library');
    const source = api ?? (!interactive && existsSync(path) ? readFileSync(path, 'utf8') : '');
    const useApi = source.startsWith('audible:');
    if (useApi && a.provider !== 'Audible') throw new Error('Wrong provider');
    const rows = useApi ? audibleLibrary(source.slice('audible:'.length)) : await browserRows(a, profile, interactive, path);
    if (!rows) return false;
    if (api) {
      const prompt = createInterface({ input: process.stdin, output: process.stdout });
      try {
        const ok = await prompt.question(
          'Sync ' + String(rows.length) + ' titles from this Audible profile to your Anima hub? [y/N] ',
        );
        if (ok.trim().toLowerCase() !== 'y') return false;
      } finally {
        prompt.close();
      }
      writeFileSync(path, api, { mode: 0o600 });
    }
    push(a, 'publish', rows);
    console.log('Refreshed ' + a.provider + ' · ' + String(rows.length) + ' records');
    return true;
  } catch (error) {
    if (error instanceof EmptyNotebook) console.error('Kindle Notebook has no annotated books. No saved books were changed.');
    push(a, error instanceof LoginRequired ? 'expired' : 'retry');
    throw error;
  }
}
function folder(id: string, mode: string) {
  if (
    !id ||
    !/^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/.test(id) ||
    !['--watch', '--once', '--forget', '--login', '--audible'].includes(mode)
  ) {
    throw new Error('Invalid options');
  }
  return join(homedir(), '.local', 'share', 'anima', 'reading', id);
}
async function tick(id: string, profile: string, mode: string) {
  const a = account(id);
  if (!a) return false;
  if (mode === '--audible') {
    if (a.provider !== 'Audible' || !process.argv[4]) throw new Error('Select an Audible account and local profile');
    return sync(a, profile, false, 'audible:' + process.argv[4]);
  }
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
