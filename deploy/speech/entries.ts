// What Anima must know to install one archive of `anima_speech`: K11 Section 6 for the source, Section 9.1 for the signed list.
import { folderDigest, sha256, type Packed } from "./tar.ts";

export const PROGRAM = "anima-speech";

export interface Archive { version: string; bytes: Uint8Array; files: Packed[] }

export const folderOf = (version: string): string => `${PROGRAM}-${version}`;
export const fileOf = (version: string): string => `${folderOf(version)}-macos-arm64.tar.gz`;

/** The daemon takes a runtime only from GitHub (`release_hosts` in crates/daemon-core). */
const addressOf = (version: string): string => `https://github.com/TheArctesian/anima.ing/releases/download/speech-${version}/${fileOf(version)}`;

export function entriesOf({ version, bytes, files }: Archive) {
  const program = files.find((file) => file.name === PROGRAM);
  if (program === undefined) throw new Error("the archive has no program");
  const release = { runtime: "anima_speech", version, backend: "cpu", os: "macos", architecture: "aarch64", program: `${folderOf(version)}/${PROGRAM}` };
  return {
    /** One entry of `model-sources.json`, and of the default sources of the daemon. */
    source: { ...release, address: addressOf(version), sha256: sha256(bytes), sizeBytes: bytes.length },
    /** The folder after the unpack, which the default sources also hold. */
    bundle: { directory: folderOf(version), bytes: files.reduce((total, file) => total + file.bytes.length, 0), digest: folderDigest(files) },
    /** One entry of `release/runtime-list.json`. */
    listed: { ...release, sha256: sha256(program.bytes) },
  };
}
