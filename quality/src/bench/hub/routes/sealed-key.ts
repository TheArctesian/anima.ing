// XChaCha20-Poly1305 as `crates/hub/src/fleet/credentials/vault.rs` seals a secret, because Bun has no such cipher: a seed can then hold
// keys that the hub of the run opens. For test keys of the bench only (pure, but for the nonce).
import { createHash, randomBytes } from "node:crypto";

const NONCE_BYTES = 24;
const CONSTANTS = [0x61707865, 0x3320646e, 0x79622d32, 0x6b206574];
const ROUNDS: [number, number, number, number][] = [
  [0, 4, 8, 12], [1, 5, 9, 13], [2, 6, 10, 14], [3, 7, 11, 15], [0, 5, 10, 15], [1, 6, 11, 12], [2, 7, 8, 13], [3, 4, 9, 14],
];

const wordsOf = (bytes: Uint8Array): number[] => Array.from({ length: bytes.length / 4 }, (_, i) => Buffer.from(bytes).readUInt32LE(i * 4));
function bytesOf(words: Uint32Array): Buffer {
  const bytes = Buffer.alloc(words.length * 4);
  words.forEach((word, i) => bytes.writeUInt32LE(word, i * 4));
  return bytes;
}
/** The 20 rounds of ChaCha on a copy of the state. */
function rounds(start: Uint32Array): Uint32Array {
  const state = Uint32Array.from(start);
  const step = (a: number, b: number, d: number, turn: number): void => {
    state[a] = (state[a] ?? 0) + (state[b] ?? 0);
    const mixed = (state[d] ?? 0) ^ (state[a] ?? 0);
    state[d] = (mixed << turn) | (mixed >>> (32 - turn));
  };
  for (let round = 0; round < 10; round++) {
    for (const [a, b, c, d] of ROUNDS) {
      step(a, b, d, 16);
      step(c, d, b, 12);
      step(a, b, d, 8);
      step(c, d, b, 7);
    }
  }
  return state;
}
/** The key stream of ChaCha20 from the block `counter` on. */
function stream(key: Uint8Array, nonce: Uint8Array, counter: number, length: number): Buffer {
  const blocks = Array.from({ length: Math.ceil(length / 64) }, (_, i) => {
    const start = Uint32Array.from([...CONSTANTS, ...wordsOf(key), counter + i, ...wordsOf(nonce)]);
    return bytesOf(rounds(start).map((word, at) => word + (start[at] ?? 0)));
  });
  return Buffer.concat(blocks).subarray(0, length);
}
/** HChaCha20: the key for the last 8 bytes of a nonce of 24. */
function subkey(key: Uint8Array, nonce: Uint8Array): Buffer {
  const state = rounds(Uint32Array.from([...CONSTANTS, ...wordsOf(key), ...wordsOf(nonce)]));
  return Buffer.concat([bytesOf(state.slice(0, 4)), bytesOf(state.slice(12, 16))]);
}
const littleEndian = (bytes: Uint8Array): bigint => BigInt(`0x${Buffer.from(bytes).reverse().toString("hex") || "0"}`);
function poly1305(key: Uint8Array, message: Buffer): Buffer {
  const prime = (1n << 130n) - 5n;
  const r = littleEndian(key.subarray(0, 16)) & 0x0ffffffc0ffffffc0ffffffc0fffffffn;
  let sum = 0n;
  for (let at = 0; at < message.length; at += 16) {
    const part = message.subarray(at, at + 16);
    sum = ((sum + littleEndian(part) + (1n << BigInt(part.length * 8))) * r) % prime;
  }
  const tag = (sum + littleEndian(key.subarray(16, 32))) & ((1n << 128n) - 1n);
  return Buffer.from(tag.toString(16).padStart(32, "0"), "hex").reverse();
}
const padded = (bytes: Buffer): Buffer => Buffer.concat([bytes, Buffer.alloc((16 - (bytes.length % 16)) % 16)]);
function length64(value: number): Buffer {
  const bytes = Buffer.alloc(8);
  bytes.writeBigUInt64LE(BigInt(value));
  return bytes;
}
/** The ciphertext and its tag of 16 bytes. */
export function encrypt(key: Buffer, nonce: Buffer, { text, associated }: { text: Buffer; associated: Buffer }): Buffer {
  const own = subkey(key, nonce.subarray(0, 16));
  const short = Buffer.concat([Buffer.alloc(4), nonce.subarray(16)]);
  const mask = stream(own, short, 1, text.length);
  const hidden = Buffer.from(text.map((byte, i) => byte ^ (mask[i] ?? 0)));
  const covered = Buffer.concat([padded(associated), padded(hidden), length64(associated.length), length64(hidden.length)]);
  return Buffer.concat([hidden, poly1305(stream(own, short, 0, 32), covered)]);
}
/** `secret` in the one-column layout of the hub, sealed with the hub key and bound to `context`. */
export function seal(hubKey: Buffer, secret: string, context: string): Buffer {
  const id = createHash("sha256").update("anima/credentials/key-id/v1").update(hubKey).digest("hex").slice(0, 16);
  const associated = Buffer.concat(["anima/credentials/sealed/v1", id, context].flatMap((part) => {
    const size = Buffer.alloc(8);
    size.writeBigUInt64BE(BigInt(Buffer.byteLength(part)));
    return [size, Buffer.from(part)];
  }));
  const nonce = randomBytes(NONCE_BYTES);
  return Buffer.concat([Buffer.from([1, id.length]), Buffer.from(id), nonce, encrypt(hubKey, nonce, { text: Buffer.from(secret), associated })]);
}
