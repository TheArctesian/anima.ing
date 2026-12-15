// The stand-in device: a user-level `sshd` on a local address that prints `ready` at once and echoes what it gets.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { userInfo } from "node:os";
import { join } from "node:path";
import { sleep } from "../processes.ts";

export interface StandIn {
  address: string;
  port: number;
  username: string;
  privateKey: string;
  keyFile: string;
  stop: () => Promise<void>;
}

export class SshdFailed extends Error {
  constructor(step: string, detail: string) {
    super(`bench: stand-in sshd, ${step}: ${detail}`);
    this.name = "SshdFailed";
  }
}

export const READY = "ready";

function keygen(file: string): void {
  const done = Bun.spawnSync(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", "bench", "-f", file]);
  if (done.exitCode !== 0) throw new SshdFailed("ssh-keygen", done.stderr.toString());
}

/** `sshd_config` of the stand-in (pure): key login only, no PAM, no motd; the forced command ends the shell's own start cost. */
export function sshdConfig(dir: string, address: string, port: number): string {
  return [
    `Port ${port}`, `ListenAddress ${address}`, `HostKey ${join(dir, "host")}`, `PidFile ${join(dir, "sshd.pid")}`,
    `AuthorizedKeysFile ${join(dir, "authorized_keys")}`, "PasswordAuthentication no", "KbdInteractiveAuthentication no",
    "PubkeyAuthentication yes", "UsePAM no", "StrictModes no", "PrintMotd no", "LogLevel ERROR",
    `ForceCommand printf '${READY}\\r\\n'; exec cat`,
  ].join("\n") + "\n";
}

export async function startSshd(dir: string, address: string, port: number): Promise<StandIn> {
  mkdirSync(dir, { recursive: true, mode: 0o700 });
  keygen(join(dir, "host"));
  keygen(join(dir, "user"));
  writeFileSync(join(dir, "authorized_keys"), readFileSync(join(dir, "user.pub"), "utf8"));
  writeFileSync(join(dir, "sshd_config"), sshdConfig(dir, address, port));
  const child = Bun.spawn(["/usr/bin/sshd", "-D", "-e", "-f", join(dir, "sshd_config")], { stdout: Bun.file(join(dir, "sshd.log")), stderr: Bun.file(join(dir, "sshd.log")) });
  for (let wait = 0; wait < 100; wait++) {
    const probe = Bun.spawnSync(["bash", "-c", `exec 3<>/dev/tcp/${address}/${port}`], { stderr: "ignore" });
    if (probe.exitCode === 0) {
      return {
        address, port, username: userInfo().username, keyFile: join(dir, "user"), privateKey: readFileSync(join(dir, "user"), "utf8"),
        stop: async () => { child.kill("SIGTERM"); await child.exited; },
      };
    }
    if (child.exitCode !== null) break;
    await sleep(50);
  }
  child.kill("SIGTERM");
  throw new SshdFailed("start", readFileSync(join(dir, "sshd.log"), "utf8").slice(0, 600));
}
