// The second factor of the operator of the gate (SEC-002): in the link mode the hub signs in no
// operator without it (FRN-007). RFC 6238 with HMAC-SHA-1, 6 digits and steps of 30 s. Pure.
import { createHmac } from "node:crypto";

export const STEP_MS = 30_000;
const ALPHABET = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/** RFC 4648 base32, as `anima-hub operator totp <name> --new` gives the secret; padding is optional. */
export function base32(text: string): Uint8Array {
  const clean = text.replace(/=+$/, "").toUpperCase();
  const bytes: number[] = [];
  let bits = 0;
  let value = 0;
  for (const letter of clean) {
    const index = ALPHABET.indexOf(letter);
    if (index === -1) throw new Error("the secret is not base32");
    value = (value << 5) | index;
    bits += 5;
    if (bits >= 8) {
      bits -= 8;
      bytes.push((value >> bits) & 0xff);
    }
  }
  return Uint8Array.from(bytes);
}

/** The code of `step` (RFC 4226 dynamic truncation), six ASCII digits. */
export function totpCode(secret: Uint8Array, step: number): string {
  if (!Number.isSafeInteger(step) || step < 0) throw new Error(`no time step: ${step}`);
  const counter = Buffer.alloc(8);
  counter.writeBigUInt64BE(BigInt(step));
  const digest = createHmac("sha1", secret).update(counter).digest();
  const offset = (digest[19] ?? 0) & 0x0f;
  const number = digest.readUInt32BE(offset) & 0x7fffffff;
  return String(number % 1_000_000).padStart(6, "0");
}

/**
 * The step of the next sign-in: the step of `nowMs`, or the step after the last one used when
 * that is later, since the hub takes no step twice. Undefined when that step is more than the one
 * step of drift ahead that the hub accepts: the caller waits.
 */
export function nextStep(nowMs: number, lastUsed: number | undefined): number | undefined {
  const current = Math.floor(nowMs / STEP_MS);
  const step = lastUsed === undefined ? current : Math.max(current, lastUsed + 1);
  return step > current + 1 ? undefined : step;
}
