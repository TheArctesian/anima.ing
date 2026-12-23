// The sub-commands of the harness for the database: the carried PostgreSQL (`anima-database`), and the daily and migration work of the hub in it.
import type { Command } from "../command.ts";
import { auditChain } from "./upkeep/audit-chain.ts";
import { carriedFleet } from "./carried-fleet.ts";
import { cleanup } from "./upkeep/cleanup.ts";
import { backup, restore, verify } from "./copies.ts";
import { batchLog } from "./disk/batch-log.ts";
import { fleetSize, newClusterSize } from "./disk/sizes.ts";
import { cleanStart, firstStart, startAfterKill, status, stop } from "./lifecycle.ts";
import { migrateFresh } from "./migrate-fresh.ts";
import { migrateServing } from "./migrate-serving.ts";
import { newPositions } from "./new-positions.ts";
import { serverMemory } from "./server-memory.ts";
import { partitionCheck, partitionDay } from "./upkeep/partitions.ts";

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
  "d10-cleanup": cleanup,
  "d11-migrate-serving": migrateServing,
  "d12-partition-day": partitionDay,
  "d13-partition-check": partitionCheck,
  "d14-audit-chain": auditChain,
  "d15-new-positions": newPositions,
  "d16-server-memory": serverMemory,
  "d17-size-new-cluster": newClusterSize,
  "d18-size-fleet": fleetSize,
  "d19-batch-log": batchLog,
};
