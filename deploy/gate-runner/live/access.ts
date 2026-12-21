import { syncPolicy } from "./policy.ts";
import { createHash } from "node:crypto";
import { join } from "node:path";
import { homedir } from "node:os";
import { lstatSync, mkdirSync } from "node:fs";
import { MacTests } from "../pilot/controller.ts";
import { snapshot } from "../pilot/inventory.ts";
import { Pilot } from "../pilot/store.ts";

// The trial has no production endpoint. Refuse a renamed, replaced or public repository.
export const repository = "TheArctesian/anima-runner-lab-20261221-b8";
export const revision = "29a3205aedb16fc3a653f37ac2f175d1df990600";

export function command(cmd: string[], input?: string, timeout = 25_000) {
  const result = Bun.spawnSync({ cmd, stdin: input === undefined ? "ignore" : Buffer.from(input),
    stderr: "ignore", timeout });
  if (!result.success) throw new Error(`${cmd[0]} request failed`);
  return result.stdout;
}

export function api(path: string, body?: Record<string, unknown> | "DELETE"): unknown {
  const args = ["gh", "api", "-H", "X-GitHub-Api-Version: 2026-03-10", `repos/${repository}${path}`];
  if (body === "DELETE") args.push("-X", "DELETE");
  else if (body) args.push("-X", "POST", "--input", "-");
  const output = body ? command(args, body === "DELETE" ? undefined : JSON.stringify(body)).toString() : readOnly(args);
  return output.trim() ? JSON.parse(output) as unknown : null;
}

export function record(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

// Retry only transport failures on reads. Never issue a second dispatch.
function readOnly(args: string[]) {
  for (let attempt = 0; ; attempt++) {
    try {
      return command(args, undefined, 8500).toString();
    } catch (error) {
      if (attempt >= 2) throw error;
      Bun.sleepSync(500 * (attempt + 1));
    }
  }
}

export function verifyRepo() {
  const repo = api("");
  if (!record(repo) || repo.id !== 1505115741 || repo.private !== true || repo.full_name !== repository
    || repo.default_branch !== "main" || repo.fork !== false) throw new Error("Wrong trial repository");
  const ref = api("/git/ref/heads/main");
  if (!record(ref) || !record(ref.object) || ref.object.sha !== revision) throw new Error("Unreviewed test revision");
}

export function accountKey() {
  const auth: unknown = JSON.parse(command(["anima", "--no-input", "auth", "status", "--json"]).toString());
  if (!record(auth) || auth.tokenKind !== "LOGIN" || !record(auth.operator)
    || typeof auth.operator.id !== "string" || typeof auth.hub !== "string") throw new Error("Operator login required");
  return createHash("sha256").update(JSON.stringify([auth.hub, auth.operator.id, repository])).digest("hex");
}

export function openAccount(mode: "live" | "preview" = "live") {
  const login = accountKey();
  const key = mode === "preview" ? login + "-preview" : login;
  const folder = join(homedir(), ".anima-builder-trial");
  mkdirSync(folder, { mode: 0o700, recursive: true });
  const stat = lstatSync(folder);
  if (!stat.isDirectory() || stat.uid !== process.getuid?.() || (stat.mode & 0o077)) throw new Error("Unsafe state directory");
  // Allow GitHub five minutes to cancel, plus verification and new guest startup.
  const store = new Pilot(join(folder, key + ".sqlite"), 480_000);
  const check = () => {
    if (accountKey() !== login) throw new Error("Anima account changed");
  };
  const refresh = () => {
    check();
    let response: unknown = null;
    try {
      response = JSON.parse(command(["anima", "--no-input", "api", "-"],
        "query AccountGate { macTestBuilders { enabled excluded } }", 5000).toString()) as unknown;
    } catch { /* Missing consent always disables local placement. */ }
    check();
    syncPolicy(store, response);
  };
  const active = new Set<number>();
  const tasks = new MacTests(store, ids => {
    check();
    return snapshot(new Map([...ids].filter(([id]) => active.has(id))), repository);
  });
  return { check, refresh, store, tasks, folder, key, active };
}

export type Session = ReturnType<typeof openAccount>;
