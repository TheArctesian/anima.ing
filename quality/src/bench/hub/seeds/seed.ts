// Rows that the fleet template leaves empty, added to a run database before its hub starts: `--seed work,audit:1000` runs work.sql, and audit.sql with
// the psql variable `rows` set to 1000.
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { psql, type Server } from "../../postgres.ts";

const fileOf = (seed: string): string => join(import.meta.dir, `${seed.split(":")[0]}.sql`);

/** The names of `--seed a,b`; each is a file beside this one. */
export function seedsOf(value: string | undefined): string[] {
  const names = value === undefined ? [] : value.split(",");
  for (const name of names) if (!existsSync(fileOf(name))) throw new Error(`bench: no seed named ${name}`);
  return names;
}
export function plant(server: Server, database: string, seeds: string[]): void {
  for (const seed of seeds) {
    const rows = seed.split(":")[1];
    psql(server, database, readFileSync(fileOf(seed), "utf8"), rows === undefined ? {} : { rows });
  }
}
