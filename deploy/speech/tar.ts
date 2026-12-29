// A .tar.gz whose bytes depend only on its files and its time, and the digest of its folder that the daemon checks.
import { createHash } from "node:crypto";
import { gzipSync } from "node:zlib";

export interface Packed { name: string; bytes: Uint8Array; program: boolean }

const BLOCK = 512;
/** The longest name of a file in the header. */
const NAME_BYTES = 100;

export const sha256 = (bytes: Uint8Array): string => createHash("sha256").update(bytes).digest("hex");

/** By bytes, not by the language of the machine. */
const inOrder = (files: Packed[]): Packed[] => [...files].sort((a, b) => Buffer.compare(Buffer.from(a.name), Buffer.from(b.name)));

function header(name: string, size: number, mode: number, time: number): Buffer {
  if (!/^[\x21-\x7e]+$/.test(name) || name.length > NAME_BYTES) throw new Error(`the name ${name} does not fit in the archive`);
  const block = Buffer.alloc(BLOCK);
  const octal = (value: number, at: number, length: number) => block.write(`${value.toString(8).padStart(length - 1, "0")}\0`, at, "ascii");
  block.write(name, 0, "ascii");
  octal(mode, 100, 8);
  octal(0, 108, 8);
  octal(0, 116, 8);
  octal(size, 124, 12);
  octal(time, 136, 12);
  block.write("        ", 148, "ascii");
  block.write("0", 156, "ascii");
  block.write("ustar\x0000", 257, "ascii");
  const sum = block.reduce((total, byte) => total + byte, 0);
  block.write(`${sum.toString(8).padStart(6, "0")}\0 `, 148, "ascii");
  return block;
}

/** Each file in the one folder `folder`; `time` is in seconds since 1970. */
export function archive(folder: string, files: Packed[], time: number): Uint8Array {
  const parts: Uint8Array[] = inOrder(files).flatMap((file) => [
    header(`${folder}/${file.name}`, file.bytes.length, file.program ? 0o755 : 0o644, time),
    file.bytes,
    Buffer.alloc((BLOCK - (file.bytes.length % BLOCK)) % BLOCK),
  ]);
  return gzipSync(Buffer.concat([...parts, Buffer.alloc(2 * BLOCK)]), { level: 9 });
}

/** The digest of `crates/daemon/src/model/install/bundle.rs`: each name, NUL, and the SHA-256 of the file. */
export function folderDigest(files: Packed[]): string {
  const tree = createHash("sha256");
  for (const file of inOrder(files)) {
    tree.update(`${file.name}\0`);
    tree.update(createHash("sha256").update(file.bytes).digest());
  }
  return tree.digest("hex");
}
