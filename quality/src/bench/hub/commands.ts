// The sub-commands of the harness for the hub: one for each metric, named by its id in the scorecard.
import type { Command } from "../command.ts";
import { axumRow } from "./control.ts";
import { ingest } from "./ingest.ts";
import { hubMemory } from "./memory.ts";
import { operations } from "./measure.ts";
import { ingestToSocket } from "./socket.ts";
import { migrateCurrent } from "./start/migrate.ts";
import { hubStart } from "./start/first-read.ts";
import { sessionContent } from "./threads/session-content.ts";
import { threadLive } from "./threads/live.ts";
import { attachments } from "./writes/attachment.ts";
import { write } from "./writes/device-name.ts";
import { locationFixes } from "./writes/location-fix.ts";
import { queueApplies } from "./writes/queue-apply.ts";

export const commands: Record<string, Command> = {
  "s6-hub-start": hubStart,
  "s6-hub-migrate": migrateCurrent,
  "s7-operations": operations,
  "g1-ingest": ingest,
  "g2-write": write,
  "g4-queue-apply": queueApplies,
  "g3-hub-memory": hubMemory,
  "g6-attachment": attachments,
  "g7-location-fix": locationFixes,
  "s8-ingest-to-socket": ingestToSocket,
  "s13-thread-live": threadLive,
  "s14-session-content": sessionContent,
  "c-axum-row": axumRow,
};
