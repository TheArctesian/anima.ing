// The sub-commands of the harness for the hub: one for each metric, named by its id in the scorecard.
import type { Command } from "../command.ts";
import { pushChecks } from "./checks/push-check.ts";
import { schedulerRounds } from "./checks/scheduler.ts";
import { scrapes } from "./checks/scrape.ts";
import { axumRow } from "./control.ts";
import { sourceArtifacts } from "./daemon-routes/artifact.ts";
import { workClaims } from "./daemon-routes/claim.ts";
import { modelRoutes } from "./daemon-routes/model-address.ts";
import { ingest } from "./ingest.ts";
import { hubMemory } from "./memory.ts";
import { operations } from "./measure.ts";
import { ingestToSocket } from "./socket.ts";
import { routeConnect } from "./routes/connect.ts";
import { routeTable } from "./routes/table.ts";
import { migrateCurrent } from "./start/migrate.ts";
import { hubStart } from "./start/first-read.ts";
import { commandPolls } from "./threads/command-poll.ts";
import { promptDelivery } from "./threads/prompt-delivery.ts";
import { sessionContent } from "./threads/session-content.ts";
import { threadLive } from "./threads/live.ts";
import { auditWalk } from "./upkeep/audit-walk.ts";
import { idle } from "./upkeep/idle.ts";
import { retention } from "./upkeep/retention.ts";
import { webClient } from "./web-client/load.ts";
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
  "g8-work-claim": workClaims,
  "g9-source-artifact": sourceArtifacts,
  "g10-push-check": pushChecks,
  "g11-metrics-scrape": scrapes,
  "g12-check-scheduler": schedulerRounds,
  "g13-hub-idle": idle,
  "g14-retention": retention,
  "g15-audit-walk": auditWalk,
  "g16-route-connect": routeConnect,
  "g17-route-table": routeTable,
  "g18-model-route": modelRoutes,
  "g19-command-poll": commandPolls,
  "s8-ingest-to-socket": ingestToSocket,
  "s13-thread-live": threadLive,
  "s14-session-content": sessionContent,
  "s106-agent-prompt": promptDelivery,
  "s17-web-client": webClient,
  "c-axum-row": axumRow,
};
