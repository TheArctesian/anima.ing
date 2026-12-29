import { Database } from 'bun:sqlite';
import { randomUUID } from 'node:crypto';

const periods = { recovery: 30, drift: 120, nightly: 1440, daily: 1440, weekly: 10080 };
type Task = keyof typeof periods;

/** Local schedules run on Hong Kong time. Weekly windows start on Monday. */
export function windowKey(task: Task, now: number) {
  if (!Object.hasOwn(periods, task)) throw new Error('Unknown schedule');
  const minute = Math.floor(now / 60000) + 8 * 60;
  const start = task === 'weekly' ? 4 * 1440 : 0;
  return task + '-' + String(Math.floor((minute - start) / periods[task]));
}

export function windows(file: string) {
  const db = new Database(file, { create: true });
  db.run('PRAGMA busy_timeout=3000');
  db.run('CREATE TABLE IF NOT EXISTS work (window TEXT PRIMARY KEY, task TEXT, token TEXT UNIQUE, started INTEGER, finished INTEGER, evidence TEXT)');
  db.run('CREATE UNIQUE INDEX IF NOT EXISTS solo ON work ((1)) WHERE finished IS NULL');
  const active = () => db.query('SELECT * FROM work WHERE finished IS NULL').get();
  return {
    active,
    history: () => db.query('SELECT window, task, finished, evidence FROM work WHERE finished IS NOT NULL ORDER BY finished DESC LIMIT 20').all(),
    claim(task: Task, now: number) {
      const key = windowKey(task, now);
      const token = randomUUID();
      const changed = db.run('INSERT OR IGNORE INTO work(window,task,token,started) VALUES(?,?,?,?)', [key, task, token, now]);
      return changed.changes ? { claimed: true, key, token } : { claimed: false, key, active: active() };
    },
    finish(token: string, evidence: string) {
      if (!evidence.trim()) throw new Error('Record the outcome');
      const result = db.run('UPDATE work SET finished=?, evidence=? WHERE token=? AND finished IS NULL', [Date.now(), evidence, token]);
      if (!result.changes) throw new Error('No matching active claim');
    },
    close: () => db.close(),
  };
}
