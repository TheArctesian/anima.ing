import { Database } from "bun:sqlite";
import { randomUUID } from "node:crypto";
import { join } from "node:path";
import { type Session } from "./access.ts";
import { dispatch, reconcile, type Scenario } from "./github.ts";

// No second dispatch on a lost receipt. The disposable trial has a finite budget across restarts.
export function send(session: Session, parent: number, target: string, scenario: Scenario) {
  session.check();
  const db = new Database(join(session.folder, session.key + ".dispatch.sqlite"));
  try {
    db.exec(`PRAGMA busy_timeout=5000;
      CREATE TABLE IF NOT EXISTS sends(ticket TEXT PRIMARY KEY, parent INTEGER, target TEXT,
        child INTEGER, UNIQUE(parent,target))`);
    const ticket = randomUUID();
    db.transaction(() => {
      const count = db.query<{ n: number }, []>("SELECT count(*) AS n FROM sends").get()?.n;
      if (count === undefined || count >= 24) throw new Error("Disposable workflow cap reached");
      db.run("INSERT INTO sends(ticket,parent,target) VALUES(?,?,?)", [ticket, parent, target]);
    }).immediate();
    let child;
    try {
      child = dispatch(ticket, target, scenario);
    } catch (error) {
      child = reconcile(ticket, target);
      if (!child) throw error;
    }
    db.run("UPDATE sends SET child=? WHERE ticket=?", [child.run, ticket]);
    return child;
  } finally { db.close(); }
}
