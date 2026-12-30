// The stand-in device: a user-level `sshd` on a local address that prints `ready` at once; its terminal echoes each key, and the first line starts a flood of output.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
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
const FLOOD_LINE = `${"output of a program ".repeat(4).slice(0, 79)}\n`;
const FLOOD_LINES = 625_000;
/** The last line of the flood. */
export const FLOOD_END = "end of the flood";
/** What the first line brings at least: 50 MB in lines of 80 bytes, to each of which the terminal adds a carriage return (macOS now and
 * then a second one). */
export const FLOOD_BYTES = FLOOD_LINES * (FLOOD_LINE.length + 1);

function keygen(file: string): void {
  const done = Bun.spawnSync(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", "bench", "-f", file]);
  if (done.exitCode !== 0) throw new SshdFailed("ssh-keygen", done.stderr.toString());
}

/** Where macOS, Debian and Arch keep the SFTP server of OpenSSH. */
const SFTP_SERVERS = ["/usr/libexec/sftp-server", "/usr/lib/openssh/sftp-server", "/usr/lib/ssh/sftp-server"];

/**
 * `sshd_config` of the stand-in (pure): key login only, no PAM, no motd; the forced command ends the shell's own start cost, and runs
 * the SFTP server when the client asks for that.
 */
export function sshdConfig(dir: string, address: string, port: number, sftpServer: string): string {
  return [
    `Port ${port}`, `ListenAddress ${address}`, `HostKey ${join(dir, "host")}`, `PidFile ${join(dir, "sshd.pid")}`,
    `AuthorizedKeysFile ${join(dir, "authorized_keys")}`, "PasswordAuthentication no", "KbdInteractiveAuthentication no",
    "PubkeyAuthentication yes", "UsePAM no", "StrictModes no", "PrintMotd no", "LogLevel ERROR", `Subsystem sftp ${sftpServer}`,
    `ForceCommand [ -n "$SSH_ORIGINAL_COMMAND" ] && exec "$SSH_ORIGINAL_COMMAND"; printf '${READY}\\r\\n'; read -r line && cat ${join(dir, "flood")}; exec cat`,
  ].join("\n") + "\n";
}

export async function startSshd(dir: string, address: string, port: number): Promise<StandIn> {
  mkdirSync(dir, { recursive: true, mode: 0o700 });
  keygen(join(dir, "host"));
  keygen(join(dir, "user"));
  writeFileSync(join(dir, "authorized_keys"), readFileSync(join(dir, "user.pub"), "utf8"));
  writeFileSync(join(dir, "flood"), `${FLOOD_LINE.repeat(FLOOD_LINES)}${FLOOD_END}\n`);
  writeFileSync(join(dir, "sshd_config"), sshdConfig(dir, address, port, SFTP_SERVERS.find(existsSync) ?? "internal-sftp"));
  const child = Bun.spawn([Bun.which("sshd") ?? "/usr/sbin/sshd", "-D", "-e", "-f", join(dir, "sshd_config")], { stdout: Bun.file(join(dir, "sshd.log")), stderr: Bun.file(join(dir, "sshd.log")) });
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
