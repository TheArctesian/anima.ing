// The archive of `anima_speech` (contracts/compute/voice-models.md, Section 7). Nothing here builds or downloads.
import { afterAll, describe, expect, test } from "bun:test";
import { mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { entriesOf } from "../../speech/entries.ts";
import { LIBRARIES, LICENCES } from "../../speech/inputs.ts";
import { packagesOf, type Metadata } from "../../speech/licences.ts";
import { archive, folderDigest, type Packed } from "../../speech/tar.ts";

const ROOT = join(import.meta.dir, "..", "..", "..");
const ROOM = mkdtempSync(join(tmpdir(), "speech-archive-"));
afterAll(() => {
  rmSync(ROOM, { recursive: true, force: true });
});

const file = (name: string, text: string, program = false): Packed => ({ name, bytes: new TextEncoder().encode(text), program });
const FILES = [file("anima-speech", "x".repeat(700), true), file("LICENSE", ""), file("lib.dylib", "y".repeat(512))];

describe("the archive of anima_speech", () => {
  test("tar reads each file with its bytes and mode, and the order of the files changes nothing", () => {
    const bytes = archive("anima-speech-v1", FILES, 1_700_000_000);
    expect(Buffer.from(archive("anima-speech-v1", [...FILES].reverse(), 1_700_000_000)).equals(Buffer.from(bytes))).toBe(true);
    const packed = join(ROOM, "one.tar.gz");
    writeFileSync(packed, bytes);
    const done = Bun.spawnSync(["tar", "-xzf", packed, "-C", ROOM], { stdout: "ignore", stderr: "pipe" });
    expect([done.exitCode, done.stderr.toString()]).toEqual([0, ""]);
    for (const { name, bytes: wanted, program } of FILES) {
      const path = join(ROOM, "anima-speech-v1", name);
      expect(readFileSync(path).equals(Buffer.from(wanted)), name).toBe(true);
      expect((statSync(path).mode & 0o100) !== 0, name).toBe(program);
    }
  });

  test("a name that the header cannot hold is refused", () => {
    expect(() => archive("a", [file("b".repeat(99), "")], 0)).toThrow("does not fit");
    expect(() => archive("a", [file("é", "")], 0)).toThrow("does not fit");
  });

  test("the digest is the one that the daemon computes", () => {
    // The folder and the digest of the test in crates/daemon/src/model/install/bundle.rs.
    expect(folderDigest([file("llama-server", "test")])).toBe("7915f374144ea5514452ba856baf117520cbdb9fbc0b020dedd6aeab768f7a38");
  });

  test("the entries name one program in one folder, and an archive that the daemon can fetch", () => {
    const { source, bundle, listed } = entriesOf({ version: "v1", bytes: new Uint8Array(3), files: FILES });
    expect(source.address).toBe("https://github.com/TheArctesian/anima.ing/releases/download/speech-v1/anima-speech-v1-macos-arm64.tar.gz");
    expect([source.program, listed.program, bundle.directory]).toEqual(["anima-speech-v1/anima-speech", "anima-speech-v1/anima-speech", "anima-speech-v1"]);
    expect([source.sizeBytes, bundle.bytes]).toEqual([3, 1212]);
    expect(listed.sha256).not.toBe(source.sha256);
  });

  test("a package that only a test or a build uses gives no licence", () => {
    const one = (id: string, source: string | null = "registry") => ({ id, name: id, version: "1.0.0", license: "MIT", source, manifest_path: `/${id}/Cargo.toml` });
    const uses = (pkg: string, kind: string | null) => ({ pkg, dep_kinds: [{ kind }] });
    const metadata: Metadata = {
      packages: [one("program", null), one("b"), one("a"), one("tested"), one("built"), one("unused")],
      resolve: { nodes: [{ id: "program", deps: [uses("b", null), uses("tested", "dev"), uses("built", "build")] }, { id: "b", deps: [uses("a", null)] }] },
    };
    expect(packagesOf("program", metadata).map((each) => each.name)).toEqual(["a", "b"]);
  });

  test("the libraries are of the version whose layout the program knows, and each input is pinned", () => {
    const source = readFileSync(join(ROOT, "crates", "anima-speech", "src", "recognizer", "library.rs"), "utf8");
    const version = /VERSION: &str = "([^"]+)"/.exec(source)?.[1] ?? "none";
    expect(LIBRARIES.address).toContain(`/v${version}/`);
    for (const each of [LIBRARIES, ...LICENCES]) {
      expect(each.sha256, each.name).toMatch(/^[0-9a-f]{64}$/);
      expect(each.address, each.name).not.toMatch(/\/(main|master|HEAD)\//);
    }
  });
});
