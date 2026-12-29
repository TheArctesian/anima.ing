import { execFileSync } from 'node:child_process';
import { join } from 'node:path';
import { windows, type windowKey } from '../src/program/windows.ts';

const dir = execFileSync('git', ['rev-parse', '--path-format=absolute', '--git-common-dir'], { encoding: 'utf8' }).trim();
const work = windows(join(dir, 'anima-design-windows.sqlite'));
const [action, value, ...notes] = process.argv.slice(2);
try {
  if (action === 'status') console.log({ active: work.active(), history: work.history() });
  else if (action === 'claim') console.log(work.claim(value as Parameters<typeof windowKey>[0], Date.now()));
  else if (action === 'finish' && value) work.finish(value, notes.join(' '));
  else throw new Error('Use status, claim <schedule>, or finish <token> <outcome>');
} finally {
  work.close();
}
