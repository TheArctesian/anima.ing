// Verify the caller's local snapshot in place. Never follow links to another
// artifact, convert a model or materialize missing shards from the network.
import { createHash } from "node:crypto";
import { constants, lstatSync, realpathSync, readdirSync } from "node:fs";
import { open } from "node:fs/promises";
import { isAbsolute, join, resolve } from "node:path";

export type Pin = readonly [name: string, size: number, sha256: string];

export function localFolder(path: string, privateOnly = false) {
  if (!isAbsolute(path) || resolve(path) !== path || realpathSync(path) !== path) {
    throw new Error("Use an absolute directory without links");
  }
  const entry = lstatSync(path);
  if (!entry.isDirectory() || (entry.mode & 0o002)) throw new Error("Unsafe directory");
  if (privateOnly && (entry.uid !== process.getuid?.() || (entry.mode & 0o077))) {
    throw new Error("Expected private scratch directory");
  }
}

export async function digest(path: string, size: number, signal?: AbortSignal) {
  signal?.throwIfAborted();
  const flags = constants.O_RDONLY | constants.O_NOFOLLOW | constants.O_NONBLOCK;
  const file = await open(path, flags);
  try {
    const start = await file.stat({ bigint: true });
    if (!start.isFile() || start.size !== BigInt(size)) throw new Error("Unexpected artifact size");
    const hash = createHash("sha256");
    const buffer = Buffer.allocUnsafe(Math.min(size, 4 * 1024 * 1024));
    let remaining = size;
    while (remaining > 0) {
      signal?.throwIfAborted();
      const { bytesRead } = await file.read(buffer, 0, Math.min(remaining, buffer.length), null);
      if (!bytesRead) throw new Error("Incomplete artifact");
      hash.update(buffer.subarray(0, bytesRead));
      remaining -= bytesRead;
    }
    const end = lstatSync(path, { bigint: true });
    if (start.dev !== end.dev || start.ino !== end.ino || start.ctimeNs !== end.ctimeNs) {
      throw new Error("Artifact changed during verification");
    }
    return hash.digest("hex");
  } finally {
    await file.close();
  }
}

const documents = new Set([".gitattributes", "README.md", "LICENSE", "SHA256SUMS"]);

function names(path: string, pins: readonly Pin[]) {
  const required = new Set(pins.map(([name]) => name));
  for (const name of readdirSync(path)) {
    const entry = lstatSync(join(path, name));
    const optional = documents.has(name) && entry.size <= 1024 * 1024;
    if (!entry.isFile() || (!required.delete(name) && !optional)) throw new Error("Unexpected model entry");
  }
  if (required.size > 0) throw new Error("Missing model input");
}

export async function checkpoint(path: string, pins: readonly Pin[], signal?: AbortSignal) {
  localFolder(path);
  names(path, pins);
  for (const [name, size, expected] of pins) {
    if (await digest(join(path, name), size, signal) !== expected) throw new Error("Model digest mismatch");
  }
  names(path, pins);
}

// Hash all regular files in an installed package. Exclude only interpreter
// bytecode caches when using the isolated private Python cache prefix.
function contents(path: string, prefix: string, python: boolean, files: string[]) {
  const entries = readdirSync(join(path, prefix), { withFileTypes: true });
  if (entries.length > 512 || prefix.split("/").length > 12) throw new Error("Oversized package directory");
  for (const entry of entries) {
    if (entry.isDirectory()) {
      if (!python || entry.name !== "__pycache__") contents(path, join(prefix, entry.name), python, files);
    } else if (entry.isFile()) {
      files.push(join(prefix, entry.name));
    } else {
      throw new Error("Unexpected package entry");
    }
    if (files.length > 4096) throw new Error("Oversized runner package");
  }
}

export async function packageTree(path: string, count: number, pin: Pin, signal?: AbortSignal) {
  localFolder(path);
  const [name, total, expected] = pin;
  const files: string[] = [];
  contents(path, "", name === "exllamav3", files);
  if (files.length !== count) throw new Error("Unexpected runner package size");
  const hash = createHash("sha256");
  let remaining = total;
  for (const file of files.sort()) {
    const full = join(path, file);
    const { size } = lstatSync(full);
    remaining -= size;
    if (remaining < 0) throw new Error("Unexpected runner package content");
    hash.update(file + "\0" + String(size) + "\0" + await digest(full, size, signal) + "\n");
  }
  if (remaining || hash.digest("hex") !== expected) throw new Error("Runner package integrity check failed");
}
