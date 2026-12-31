// Builds the archive of the runtime `anima_speech` for a Mac with Apple silicon (contracts/compute/voice-models.md,
// Section 7), and the entries that a daemon needs to install it. It publishes nothing.
//
//   bun deploy/speech/archive.ts <version, as v1> <folder to write>
//
// It needs a clean checkout, because the archive names its commit as its source. It keeps what it downloads in target/speech.
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { entriesOf, fileOf, folderOf, PROGRAM } from "./entries.ts";
import { LIBRARIES, LIBRARY_FILES, LICENCES, type Input } from "./inputs.ts";
import { type Metadata, rustLicences, section, toolchainLicences } from "./licences.ts";
import { archive, type Packed, sha256 } from "./tar.ts";

const ROOT = resolve(import.meta.dir, "..", "..");
const TARGET = "aarch64-apple-darwin";
const CACHE = join(ROOT, "target", "speech");
const LOWEST_MACOS = "11.0";

function run(program: string[], env: Record<string, string> = {}): string {
  const done = Bun.spawnSync(program, { cwd: ROOT, stdout: "pipe", stderr: "inherit", env: { ...process.env, ...env } });
  if (done.exitCode !== 0) throw new Error(`${program.slice(0, 2).join(" ")} ended with ${done.exitCode}`);
  return done.stdout.toString().trim();
}

async function input({ name, address, sha256: wanted }: Input): Promise<Uint8Array> {
  const kept = join(CACHE, wanted);
  if (existsSync(kept)) {
    const bytes = readFileSync(kept);
    if (sha256(bytes) === wanted) return bytes;
  }
  const answer = await fetch(address);
  if (!answer.ok) throw new Error(`${name}: ${address} answered ${answer.status}`);
  const bytes = new Uint8Array(await answer.arrayBuffer());
  const found = sha256(bytes);
  if (found !== wanted) throw new Error(`${name}: the SHA-256 is ${found}, not ${wanted}`);
  mkdirSync(CACHE, { recursive: true });
  writeFileSync(kept, bytes);
  return bytes;
}

/** No path of the person who builds goes into the program: the compiler writes short names in their place. */
function build(sysroot: string): Uint8Array {
  const cargo = process.env["CARGO_HOME"] ?? join(homedir(), ".cargo");
  const names = [[homedir(), "/home"], [cargo, "/cargo"], [sysroot, "/rust"], [ROOT, "/anima"]].map(([from, to]) => `--remap-path-prefix=${from}=${to}`);
  const env = {
    CARGO_ENCODED_RUSTFLAGS: names.join("\x1f"),
    CARGO_INCREMENTAL: "0",
    CARGO_PROFILE_RELEASE_STRIP: "none",
    MACOSX_DEPLOYMENT_TARGET: LOWEST_MACOS,
  };
  run(["cargo", "build", "--release", "--locked", "--package", PROGRAM, "--bin", PROGRAM, "--target", TARGET], env);
  const room = mkdtempSync(join(tmpdir(), "anima-speech-"));
  try {
    const program = join(room, PROGRAM);
    writeFileSync(program, readFileSync(join(process.env["CARGO_TARGET_DIR"] ?? join(ROOT, "target"), TARGET, "release", PROGRAM)), { mode: 0o755 });
    run(["/usr/bin/strip", "-x", program]);
    // macOS on Apple silicon starts no program without a signature, and `strip` ends the one of the linker.
    run(["/usr/bin/codesign", "--force", "--sign", "-", "--identifier", "ing.anima.speech", program]);
    return readFileSync(program);
  } finally {
    rmSync(room, { recursive: true, force: true });
  }
}

async function libraries(): Promise<Packed[]> {
  const bytes = await input(LIBRARIES);
  const room = mkdtempSync(join(tmpdir(), "anima-speech-"));
  try {
    const packed = join(room, "libraries.tar.bz2");
    writeFileSync(packed, bytes);
    const paths = LIBRARY_FILES.map((name) => `${LIBRARIES.name}/lib/${name}`);
    run(["/usr/bin/tar", "-xjf", packed, "-C", room, ...paths]);
    return paths.map((path, at) => {
      run(["/usr/bin/codesign", "--verify", "--strict", join(room, path)]);
      return { name: LIBRARY_FILES[at] ?? "", bytes: readFileSync(join(room, path)), program: false };
    });
  } finally {
    rmSync(room, { recursive: true, force: true });
  }
}

async function licences(sysroot: string, commit: string): Promise<Packed[]> {
  const metadata = JSON.parse(run(["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", TARGET])) as Metadata;
  const texts = await Promise.all(LICENCES.map(async (each) => section(each.name, new TextDecoder().decode(await input(each)))));
  const source = `The source of anima-speech is https://github.com/TheArctesian/anima.ing at the commit ${commit}.\n`;
  const text = (name: string, content: string): Packed => ({ name, bytes: new TextEncoder().encode(content), program: false });
  return [
    text("LICENSE", readFileSync(join(ROOT, "LICENSE"), "utf8")),
    text("SOURCE", source),
    text("LICENSES-libraries", texts.join("")),
    text("LICENSES-rust", toolchainLicences(sysroot) + rustLicences(PROGRAM, metadata)),
  ];
}

function refusePrivate(files: Packed[]): void {
  const home = Buffer.from(homedir());
  const found = files.find((file) => Buffer.from(file.bytes).includes(home));
  if (found !== undefined) throw new Error(`${found.name} holds the home folder of the person who builds`);
}

async function main([version, folder]: string[]): Promise<void> {
  if (version === undefined || folder === undefined || !/^v[1-9][0-9]{0,8}$/.test(version)) throw new Error("usage: archive.ts <version, as v1> <folder to write>");
  if (process.platform !== "darwin" || process.arch !== "arm64") throw new Error("it builds only on a Mac with Apple silicon");
  if (run(["git", "status", "--porcelain"]) !== "") throw new Error("the checkout has changes that are not in a commit");
  const [commit = "", time = ""] = run(["git", "log", "-1", "--format=%H %ct"]).split(" ");
  const sysroot = run(["rustc", "--print", "sysroot"]);
  const files = [{ name: PROGRAM, bytes: build(sysroot), program: true }, ...(await libraries()), ...(await licences(sysroot, commit))];
  refusePrivate(files);
  const bytes = archive(folderOf(version), files, Number(time));
  const entries = entriesOf({ version, bytes, files });
  mkdirSync(folder, { recursive: true });
  writeFileSync(join(folder, fileOf(version)), bytes);
  writeFileSync(join(folder, `${folderOf(version)}.json`), `${JSON.stringify(entries, null, 2)}\n`);
  console.log(`${join(folder, fileOf(version))}: ${bytes.length} bytes, ${entries.source.sha256}`);
}

await main(process.argv.slice(2));
