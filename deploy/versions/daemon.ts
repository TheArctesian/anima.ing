// A daemon of one version for one device of the gate: its own home, its own stand-in link, its enrolment.
import { join } from "node:path";
import { startLink, type StandInLink } from "./link.ts";
import { privateFolder, run, serve, tail, type Serving } from "./processes.ts";
import { program, type Programs } from "./programs.ts";

export interface Daemon {
  programs: Programs;
  folder: string;
  link: StandInLink;
  serving: Serving;
}

function environment(folder: string): Record<string, string> {
  return {
    PATH: process.env["PATH"] ?? "/usr/bin:/bin",
    HOME: join(folder, "home"),
    LANG: "C",
    ANIMA_DAEMON_HOME: join(folder, "daemon"),
  };
}

/**
 * Enrols a new daemon home through a new stand-in link (MET-012), then starts `anima-daemon run`.
 * The code goes to the daemon on its standard input only. `hubSocket` names the hub that the link
 * reaches for each new connection, so the daemon can stay while its hub changes.
 */
export async function startDaemon(programs: Programs, folder: string, link: { device: number; hubSocket: () => string | undefined }, code: string): Promise<Daemon> {
  for (const each of [folder, join(folder, "home"), join(folder, "daemon"), join(folder, "link")]) privateFolder(each);
  const socket = join(folder, "link", "link.sock");
  const standIn = await startLink(socket, link.device, link.hubSocket);
  const enrolled = await run([program(programs, "anima-daemon"), "enrol", "-", "--hub", `unix:${socket}`], {
    env: environment(folder),
    stdin: `${code}\n`,
  });
  if (enrolled.code !== 0) {
    await standIn.stop();
    throw new Error(`the ${programs.side} daemon ${programs.version} did not enrol (exit ${enrolled.code}): ${enrolled.stderr.trim()}`);
  }
  const serving = serve([program(programs, "anima-daemon"), "run"], environment(folder), join(folder, "daemon.log"));
  return { programs, folder, link: standIn, serving };
}

/** Starts the same daemon again, with the token of its enrolment, after `daemon.serving.stop()`. */
export function runAgain(daemon: Daemon): void {
  daemon.serving = serve([program(daemon.programs, "anima-daemon"), "run"], environment(daemon.folder), join(daemon.folder, "daemon.log"));
}

export async function stopDaemon(daemon: Daemon): Promise<void> {
  await daemon.serving.stop();
  await daemon.link.stop();
}

export function daemonLog(daemon: Daemon): string {
  return `--- ${daemon.serving.log}\n${tail(daemon.serving.log)}`;
}
