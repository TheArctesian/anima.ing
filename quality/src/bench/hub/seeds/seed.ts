// Rows that the fleet template leaves empty, added to a run database before its hub starts: `--seed work,map` runs work.sql and map.sql.
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { psql, type Server } from "../../postgres.ts";

/** The names of `--seed a,b`; each is a file beside this one. */
export function seedsOf(value: string | undefined): string[] {
  const names = value === undefined ? [] : value.split(",");
  for (const name of names) if (!existsSync(join(import.meta.dir, `${name}.sql`))) throw new Error(`bench: no seed named ${name}`);
  return names;
}
export function plant(server: Server, database: string, seeds: string[]): void {
  for (const name of seeds) psql(server, database, readFileSync(join(import.meta.dir, `${name}.sql`), "utf8"));
}
