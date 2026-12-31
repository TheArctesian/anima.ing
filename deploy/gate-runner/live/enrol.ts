import { createHash } from "node:crypto";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { tmpdir } from "node:os";
import { readMachines } from "../pilot/inventory.ts";
import { available } from "../pilot/placement.ts";
import { api, command, record, verifyRepo, type Session } from "./access.ts";

export interface Binding { id: number; host: string; ticket: string; label: string }

function remote(host: string, file: string) {
  if (!/^[a-f0-9-]{36}$/.test(host)) throw new Error("Invalid device");
  return host + ":.anima-test-builder/" + file;
}

function certificate(host: string, folder: string) {
  const path = join(folder, "offer");
  try {
    command(["anima", "--no-input", "files", "get", remote(host, "current/offer"), path], undefined, 15_000);
  } catch {
    return null;
  }
  const bytes = readFileSync(path);
  if (bytes.length > 6144) throw new Error("Invalid guest offer");
  command(["openssl", "x509", "-in", path, "-checkend", "300", "-noout"]);
  return { path, ticket: createHash("sha256").update(bytes).digest("hex") };
}

function createGuest(label: string) {
  const response = api("/actions/runners/generate-jitconfig", {
    name: label, runner_group_id: 1, work_folder: "_work",
    labels: ["self-hosted", "macOS", "ARM64", "anima-vm", label],
  });
  if (!record(response) || !record(response.runner) || typeof response.runner.id !== "number"
    || typeof response.encoded_jit_config !== "string") throw new Error("Invalid registration response");
  return { id: response.runner.id, configuration: response.encoded_jit_config };
}

export function removeGuest(binding: Binding) {
  const list = api("/actions/runners?per_page=100");
  if (!record(list) || !Array.isArray(list.runners) || list.total_count !== list.runners.length)
    throw new Error("Incomplete runner inventory");
  const found: unknown = list.runners.find((r: unknown) => record(r) && r.id === binding.id);
  if (!found) return;
  if (!record(found) || found.name !== binding.label || !/^anima-lab-[a-f0-9]{24}$/.test(binding.label))
    throw new Error("Unrecognised runner");
  api("/actions/runners/" + String(binding.id), "DELETE");
}

function deliver(session: Session, host: string, folder: string, offer: { path: string; ticket: string }) {
  const label = "anima-lab-" + offer.ticket.slice(0, 24);
  session.check();
  verifyRepo();
  const guest = createGuest(label);
  const binding = { id: guest.id, host, ticket: offer.ticket, label };
  try {
    const envelope = command(["openssl", "cms", "-encrypt", "-binary", "-outform", "DER", "-aes256", offer.path],
      guest.configuration);
    const path = join(folder, "envelope");
    writeFileSync(path, envelope, { mode: 0o600 });
    session.refresh();
    const machine = readMachines()?.find(row => row.id === host);
    if (!machine || !available(machine, session.store.account()) || !session.store.registered(guest.id, host))
      throw new Error("Machine no longer eligible");
    session.check();
    command(["anima", "--no-input", "files", "put", path, remote(host, "current/" + offer.ticket + ".cms")]);
    return binding;
  } catch (error) {
    removeGuest(binding);
    throw error;
  }
}

function requestGuest(host: string, folder: string) {
  const ready = join(folder, "ready");
  try {
    command(["anima", "--no-input", "files", "get", remote(host, "ready-" + host), ready], undefined, 5000);
    if (!/^[0-9a-f]{32}$/.test(readFileSync(ready, "utf8"))) return null;
    command(["anima", "--no-input", "files", "put", ready, remote(host, "request-" + host)], undefined, 5000);
  } catch { return null; }
  const until = Date.now() + 55_000;
  while (Date.now() < until) {
    Bun.sleepSync(2500);
    const offer = certificate(host, folder);
    if (offer) return offer;
  }
  return null;
}

export function enrol(session: Session, avoid = new Set<string>()) {
  session.refresh();
  if (!session.store.account().enabled) return null;
  const hosts = readMachines() ?? [];
  for (const host of hosts) {
    if (avoid.has(host.id) || !available(host, session.store.account())) continue;
    const folder = mkdtempSync(join(tmpdir(), "anima-guest-"));
    try {
      const offer = certificate(host.id, folder) ?? requestGuest(host.id, folder);
      if (offer && session.store.takeOffer(offer.ticket)) return deliver(session, host.id, folder, offer);
    } finally { rmSync(folder, { recursive: true, force: true }); }
  }
  return null;
}

export function removed(binding: Binding) {
  const folder = mkdtempSync(join(tmpdir(), "anima-end-"));
  try {
    const receipt = join(folder, "receipt");
    command(["anima", "--no-input", "files", "get", remote(binding.host, binding.ticket + ".removed"), receipt]);
    return readFileSync(receipt, "utf8") === "removed\n";
  } catch {
    return false;
  } finally { rmSync(folder, { recursive: true, force: true }); }
}
