// Stock iamwavecut/ninfer-all 7c4ef41847d059f9ca0f741406177349ae261803
// Linux x64 CUDA 12.9 sm60..89 archive SHA-256
// 354a76fc53d661a946a9d125b53fd0a918551cceeb4c77ecf633d5ff1c991022.
import { accessSync, constants, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import type { Pilot } from "./input.ts";
import { ninferDigest, ninferFiles } from "./checkpoints.ts";
import { checkpoint, packageTree } from "./files.ts";

export async function native(path: string, signal?: AbortSignal) {
  const folder = dirname(path);
  if (join(folder, "ninfer-serve") !== path) throw new Error("Expected a stock ninfer-serve binary");
  accessSync(path, constants.X_OK);
  // Hash the dispatcher and its complete package, including the CUDA library.
  await packageTree(folder, 76, ["ninfer", 1_073_632_681, "4c537c30344f1156f59eb63cae7e28f0d981eceef051f9a99d97a170f896d33d"], signal);
}

export function argumentsFor(input: Pilot, config: string) {
  const { executable, model, drafts, port, host } = input;
  const command = [executable, join(model, ninferFiles[1][0]), "--config", config,
    "--host", "127.0.0.1", "--port", String(port), "--no-webui", "--max-context", "4096",
    "--kv-capacity", "4096", "--max-concurrency", "1", "--no-prefix-reuse", "--spec", drafts === 2 ? "mtp" : "none"];
  if (drafts === 2) command.push("--draft-tokens", "2");
  if (host) command.push("--expert-residency", "host", "--expert-cache-mib", "7168");
  return command;
}

export function authentication(input: Pilot) {
  const config = join(input.directory, "ninfer.json");
  writeFileSync(config, JSON.stringify({ "api-key": input.key }), { mode: 0o600, flag: "wx" });
  return config;
}

export async function ninfer(input: Pilot) {
  await native(input.executable, input.signal);
  await checkpoint(input.model, ninferFiles, input.signal);
  const config = authentication(input);
  return {
    command: argumentsFor(input, config), env: { HF_HUB_OFFLINE: "1" },
    artifact: ninferDigest, release: "2026-12-16.3+7c4ef41",
  };
}
