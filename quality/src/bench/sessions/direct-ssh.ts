// The device's own time: OpenSSH straight to the stand-in, from the start of `ssh` to the first output, on the same cores.
import { pinned } from "../processes.ts";
import { READY, type StandIn } from "./sshd.ts";

export class DirectSshFailed extends Error {
  constructor(detail: string) {
    super(`bench: direct ssh to the stand-in: ${detail}`);
    this.name = "DirectSshFailed";
  }
}

/** Without the 20 ms steps in which OpenSSH sends keys to hide their timing, which are no part of the device's time. */
export const spawnSsh = (standIn: StandIn) => Bun.spawn(pinned([
  "ssh", "-tt", "-i", standIn.keyFile, "-p", String(standIn.port), "-o", "IdentitiesOnly=yes", "-o", "StrictHostKeyChecking=no",
  "-o", "UserKnownHostsFile=/dev/null", "-o", "LogLevel=ERROR", "-o", "IgnoreUnknown=ObscureKeystrokeTiming",
  "-o", "ObscureKeystrokeTiming=no", `${standIn.username}@${standIn.address}`,
]), { stdin: "pipe", stdout: "pipe", stderr: "pipe" });

export async function directSshMs(standIn: StandIn): Promise<number> {
  const started = performance.now();
  const child = spawnSsh(standIn);
  try {
    const decoder = new TextDecoder();
    let seen = "";
    for await (const chunk of child.stdout) {
      seen += decoder.decode(chunk, { stream: true });
      if (seen.includes(READY)) return performance.now() - started;
    }
    throw new DirectSshFailed(`ended without output: ${(await new Response(child.stderr).text()).slice(0, 300)}`);
  } finally {
    child.kill("SIGKILL");
    await child.exited;
  }
}
