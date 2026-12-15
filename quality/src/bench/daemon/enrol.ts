// Enrol a daemon with a hub on a fleet copy: a one-time code from the hub, then `anima-daemon enrol` over the link socket.
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { FAST_CPUS } from "../processes.ts";
import { graphql, type HubSession } from "../hub/session.ts";
import { psql } from "../postgres.ts";

export class EnrolFailed extends Error {
  constructor(step: string, detail: string) {
    super(`bench: daemon enrolment, ${step}: ${detail}`);
    this.name = "EnrolFailed";
  }
}

/** A device of the fleet that the fleet fills with a daemon (`metrics_source = 'daemon'`). */
export function daemonDeviceId(hub: HubSession): string {
  const id = psql(hub.server, hub.database, "SELECT id FROM devices.devices WHERE metrics_source = 'daemon' ORDER BY name LIMIT 1;").trim();
  if (id === "") throw new EnrolFailed("device", "the fleet has no device with a daemon");
  return id;
}

export interface DaemonHome {
  /** `ANIMA_DAEMON_HOME`, a 0700 directory of the harness. */
  dir: string;
  environment: Record<string, string>;
}

export function daemonHome(base: string): DaemonHome {
  const dir = join(base, "daemon-home");
  mkdirSync(dir, { recursive: true, mode: 0o700 });
  return { dir, environment: { PATH: process.env["PATH"] ?? "/usr/bin", HOME: base, ANIMA_DAEMON_HOME: dir } };
}

export async function enrolDaemon(hub: HubSession, binary: string, home: DaemonHome, linkSocket: string): Promise<void> {
  const deviceId = daemonDeviceId(hub);
  const answer = await graphql(hub, "mutation($id: ID!) { enrolDaemon(deviceId: $id) { code } }", { id: deviceId });
  const code = (answer.body as { data?: { enrolDaemon?: { code?: string } } }).data?.enrolDaemon?.code;
  if (code === undefined) throw new EnrolFailed("code", JSON.stringify(answer.body).slice(0, 400));
  // asynchronous: the link proxy that the daemon talks to runs in this process and must keep serving
  const child = Bun.spawn(["taskset", "-c", FAST_CPUS, binary, "enrol", "-", "--hub", `unix:${linkSocket}`], {
    env: home.environment, stdin: new Blob([code]), stdout: "pipe", stderr: "pipe",
  });
  const [exitCode, stderr] = await Promise.all([child.exited, new Response(child.stderr).text()]);
  if (exitCode !== 0) throw new EnrolFailed("enrol", `exit ${exitCode}: ${stderr.slice(0, 400)}`);
}
