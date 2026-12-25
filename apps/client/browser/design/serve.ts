import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';

// The hub starts again when its files change; Vite updates the page in place.
const client = fileURLToPath(new URL('../../', import.meta.url));
const programs = [
  ['--watch', 'browser/design/hub.ts'],
  ['x', 'vite', 'dev', '--config', 'browser/design/vite.config.ts'],
].map((args) => spawn(process.execPath, args, { cwd: client, stdio: 'inherit' }));

function stop(): void {
  for (const program of programs) program.kill();
}
for (const program of programs) program.on('exit', (code) => {
  stop();
  process.exitCode = code ?? 0;
});
process.on('SIGINT', stop);
process.on('SIGTERM', stop);
