import { audibleLibrary } from './audible.ts';

import { strict as assert } from 'node:assert';
import { test } from 'node:test';
import { spawnSync } from 'node:child_process';
import { existsSync, readdirSync, readFileSync, mkdtempSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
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

void test('Audible API profiles normalize only selected fields and clean up the export', () => {
  const home = mkdtempSync(join(tmpdir(), 'anima-profile-'));
  const path = process.env.PATH;
  const tmp = process.env.TMPDIR;
  try {
    const sample = [
      { asin: 'A012345678', title: 'One', authors: 'Ada', rating: 4.2, is_finished: true },
      { asin: 'B012345678', title: 'Two', percent_complete: 10 },
    ];
    writeFileSync(
      join(home, 'audible'),
      `#!/bin/sh
[ "$1 $2 $3 $4 $5 $6 $7" = "-P books library export --format json --output" ] || exit 1
echo '${JSON.stringify(sample)}' > "$8"
`,
      { mode: 0o700 },
    );
    process.env.PATH = home;
    process.env.TMPDIR = home;
    assert.deepEqual(audibleLibrary('books'), [
      { external_id: 'A012345678', title: 'One', author: 'Ada', status: 'finished' },
      { external_id: 'B012345678', title: 'Two', author: '', status: 'reading' },
    ]);
    assert.throws(() => audibleLibrary('--help'));
    assert.throws(() => audibleLibrary('other'));
    assert.deepEqual(readdirSync(home), ['audible']);
  } finally {
    if (path === undefined) delete process.env.PATH;
    else process.env.PATH = path;
    if (tmp === undefined) delete process.env.TMPDIR;
    else process.env.TMPDIR = tmp;
    rmSync(home, { recursive: true, force: true });
  }
});

void test('a queued Audible profile sync sends only normalized rows through Anima stdin', () => {
  const home = mkdtempSync(join(tmpdir(), 'anima-queued-'));
  try {
    const id = '11111111-2222-3333-4444-555555555555';
    const dir = join(home, '.local', 'share', 'anima', 'reading', id);
    mkdirSync(dir, { recursive: true });
    writeFileSync(join(dir, 'anima-library'), 'audible:home');
    const result = join(home, 'result');
    const account = { id, provider: 'Audible', state: 'local-queued', nextRun: '2099-01-01 00:00:00+00' };
    writeFileSync(
      join(home, 'anima'),
      `#!/bin/sh
if [ "$2" = connections ]; then
 echo '${JSON.stringify({ libraryConnections: [account] })}'
else
 [ "$2 $3" = "connection -" ] || exit 2
 /bin/cat > "$HOME/result"
fi
`,
      { mode: 0o700 },
    );
    writeFileSync(
      join(home, 'audible'),
      `#!/bin/sh
[ "$2" = home ] || exit 1
echo '[{"asin":"A012345678","title":"One","rating":4.5,"date_added":"2020-02-03"}]' > "$8"
`,
      { mode: 0o700 },
    );
    const script = fileURLToPath(new URL('./companion.ts', import.meta.url));
    const run = spawnSync(process.execPath, ['--experimental-strip-types', script, id, '--once'], {
      env: { HOME: home, PATH: home, TMPDIR: home },
      timeout: 15000,
      encoding: 'utf8',
    });
    assert.equal(run.status, 0, run.stderr);
    assert.deepEqual(JSON.parse(readFileSync(result, 'utf8')), {
      input: {
        id,
        provider: 'Audible',
        action: 'publish',
        value: JSON.stringify([{ external_id: 'A012345678', title: 'One', author: '' }]),
      },
    });
    assert.doesNotMatch(run.stdout, /One|A012345678/);
  } finally {
    rmSync(home, { recursive: true, force: true });
  }
});
