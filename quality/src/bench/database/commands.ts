// The sub-commands of the harness for the carried PostgreSQL (`anima-database`).
import type { Command } from "../command.ts";
import { carriedFleet } from "./carried-fleet.ts";
import { backup, restore, verify } from "./copies.ts";
import { cleanStart, firstStart, startAfterKill, status, stop } from "./lifecycle.ts";
import { migrateFresh } from "./migrate-fresh.ts";

export const commands: Record<string, Command> = {
  "carried-fleet": carriedFleet,
  "d1-first-start": firstStart,
  "d2-start": cleanStart,
  "d3-start-after-kill": startAfterKill,
  "d4-stop": stop,
  "d5-status": status,
  "d6-backup": backup,
  "d7-restore": restore,
  "d8-verify": verify,
  "d9-migrate-fresh": migrateFresh,
};
