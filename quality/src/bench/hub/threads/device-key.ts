// The device key of a stand-in daemon, as `daemon-core/src/device_key` makes and uses it: P-256, SHA-256, signatures of 64 bytes.
import { createHash, generateKeyPairSync, randomBytes, sign, type KeyObject } from "node:crypto";

export interface DeviceKey {
  secret: KeyObject;
  /** The public key as a DER SubjectPublicKeyInfo of 91 bytes. */
  publicDer: Buffer;
}
export interface Signed {
  /** The identity of the hub, from the answer to the enrolment. */
  hub: string;
  deviceId: string;
  path: string;
  /** The body, or the values of the five headers of an archive, whose body no signature covers. */
  body: string | string[];
}
export function newDeviceKey(): DeviceKey {
  const { privateKey, publicKey } = generateKeyPairSync("ec", { namedCurve: "prime256v1" });
  return { secret: privateKey, publicDer: publicKey.export({ type: "spki", format: "der" }) };
}
function signature(key: DeviceKey, text: string): string {
  return sign("sha256", Buffer.from(text), { key: key.secret, dsaEncoding: "ieee-p1363" }).toString("base64url");
}
/** The `key` member of an enrolment: the public part, and the proof over the one-time code. */
export function keyOffer(key: DeviceKey, code: string): Record<string, string> {
  return { algorithm: "ES256", public: key.publicDer.toString("base64url"), kind: "file", proof: signature(key, `anima-device-key-v1 enrol\n${code}`) };
}
/** The header `Anima-Signature` of one POST. */
export function signatureHeader(key: DeviceKey, { hub, deviceId, path, body }: Signed, now = new Date()): string {
  const time = `${now.toISOString().slice(0, 19)}Z`;
  const nonce = randomBytes(16).toString("base64url");
  const covered = typeof body === "string" ? createHash("sha256").update(body).digest("hex") : body.join(" ");
  const text = ["anima-work-signature-v1", hub, `POST ${path}`, deviceId, time, nonce, covered].join("\n");
  const id = createHash("sha256").update(key.publicDer).digest("base64url");
  return `v1; key=${id}; time=${time}; nonce=${nonce}; sig=${signature(key, text)}`;
}
