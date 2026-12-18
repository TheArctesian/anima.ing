import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

void test('cron respects due time and expiry, forgetting a profile is local', () => {
  const home = mkdtempSync(join(tmpdir(), 'anima-reading-'));
  try {
    const id = '11111111-2222-3333-4444-555555555555';
    const profile = join(home, '.local', 'share', 'anima', 'reading', id);
    mkdirSync(profile, { recursive: true });
    writeFileSync(join(profile, 'anima-library'), 'https://www.audible.com/library/titles');
    const cli = join(home, 'anima');
    const script = fileURLToPath(new URL('./companion.ts', import.meta.url));
    const run = (mode: string) =>
      spawnSync(process.execPath, ['--experimental-strip-types', script, id, mode], {
        env: { HOME: home, PATH: home },
        encoding: 'utf8',
        timeout: 10000,
      });
    function mock(state: string) {
      const json = JSON.stringify({
        libraryConnections: [{ id, provider: 'Audible', state, nextRun: '2099-01-01 00:00:00+00' }],
      });
      writeFileSync(cli, '#!/bin/sh\n[ "$2" = connections ] || exit 1\necho \'' + json + "'\n", { mode: 0o700 });
    }
    mock('local-ready');
    assert.equal(run('--once').status, 0);
    mock('local-expired');
    assert.match(run('--once').stderr, /Sign in again/);
    mock('ready');
    assert.equal(run('--once').status, 1);
    rmSync(cli);
    assert.equal(run('--forget').status, 0);
    assert.equal(existsSync(profile), false);
  } finally {
    rmSync(home, { recursive: true, force: true });
  }
});
