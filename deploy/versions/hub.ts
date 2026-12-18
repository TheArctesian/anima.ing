// A hub of one version on one setup, in the link mode (S5): it listens on loopback for the gate
// and on its link socket for the daemons, which reach it through the stand-in link (link.ts).
import { join } from "node:path";
import type { Setup } from "./database.ts";
import { freePort, privateFolder, run, serve, tail, until, type Outcome, type Serving } from "./processes.ts";
import { program, type Programs } from "./programs.ts";

export interface Hub {
  programs: Programs;
  listen: string;
  /** The socket that the link reaches; the stand-in link connects to it for each stream. */
  linkSocket: string;
  serving: Serving;
}

/** Only what the hub needs: no variable of the runner reaches it. */
function environment(setup: Setup, urlFile: string): Record<string, string> {
  return {
    PATH: process.env["PATH"] ?? "/usr/bin:/bin",
    HOME: setup.folder,
    LANG: "C",
    ANIMA_DATABASE_URL_FILE: urlFile,
    ANIMA_KEY_FILE: setup.keyFile,
  };
}

/** `anima-hub migrate` as the owner role, as the service `migrate` of deploy/compose.yaml runs it. */
export async function migrate(programs: Programs, setup: Setup): Promise<Outcome> {
  return run([program(programs, "anima-hub"), "migrate"], { env: environment(setup, setup.ownerUrlFile) });
}

/** One command of `anima-hub` as the hub role; a secret goes on standard input only. */
export async function hubCommand(programs: Programs, setup: Setup, args: string[], stdin?: string): Promise<Outcome> {
  return run([program(programs, "anima-hub"), ...args], {
    env: environment(setup, setup.hubUrlFile),
    ...(stdin === undefined ? {} : { stdin }),
  });
}

/** `anima-hub health` of `programs`, against `listen` (ROL-035). */
export async function healthy(programs: Programs, listen: string): Promise<boolean> {
  const asked = await run([program(programs, "anima-hub"), "health"], {
    env: { PATH: process.env["PATH"] ?? "/usr/bin:/bin", LANG: "C", ANIMA_LISTEN: listen },
  });
  return asked.code === 0;
}

/** Starts the hub and waits for `anima-hub health`; a hub that ends or does not answer fails with its log. */
export async function startHub(programs: Programs, setup: Setup, name: string): Promise<Hub> {
  const listen = `127.0.0.1:${await freePort()}`;
  const linkSocket = join(privateFolder(join(setup.folder, `link-${name}`)), "hub.sock");
  const serving = serve(
    [program(programs, "anima-hub")],
    { ...environment(setup, setup.hubUrlFile), ANIMA_LISTEN: listen, ANIMA_LINK_SOCKET: linkSocket },
    join(setup.folder, `${name}.log`),
  );
  try {
    await until(`the ${programs.side} hub ${programs.version} answers anima-hub health`, 60_000, async () => {
      const ended = serving.ended();
      if (ended !== undefined) throw new Error(`the ${programs.side} hub ${programs.version} ended with ${ended}`);
      return (await healthy(programs, listen)) ? true : undefined;
    });
  } catch (error) {
    await serving.stop();
    throw new Error(`${error instanceof Error ? error.message : String(error)}\n--- ${serving.log}\n${tail(serving.log)}`, { cause: error });
  }
  return { programs, listen, linkSocket, serving };
}
