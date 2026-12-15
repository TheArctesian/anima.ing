// The environment of one `anima` process: a throwaway home, and whether the four variables that stop the re-exec are set.
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

export interface AnimaEnvironment {
  /** Throwaway `HOME`; `XDG_CONFIG_HOME` is below it. */
  home: string;
  hub?: string;
  token?: string;
}

/**
 * `anima` re-executes itself on Linux unless `ANIMA_TOKEN`, `ANIMA_TOKEN_STORE=file`, `XDG_RUNTIME_DIR` or
 * `DBUS_SESSION_BUS_ADDRESS` is set (`auth/session_bus.rs`). With a token it starts once; with none of the four it starts twice.
 */
export function animaEnvironment({ home, hub, token }: AnimaEnvironment): Record<string, string> {
  return {
    PATH: process.env["PATH"] ?? "/usr/bin",
    HOME: home,
    XDG_CONFIG_HOME: join(home, "config"),
    ...(hub === undefined ? {} : { ANIMA_HUB: hub }),
    ...(token === undefined ? {} : { ANIMA_TOKEN: token }),
  };
}

export function throwawayHome(): string {
  return mkdtempSync(join(tmpdir(), "anima-bench-home-"));
}
