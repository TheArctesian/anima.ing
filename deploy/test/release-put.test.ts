// deploy/bin/release-put and the refusals of deploy/bin/daemon-build (task U2; ROL-005, R-897).
// The bucket is a folder and `aws` and `curl` are fakes: no network and no credential.
import { afterEach, beforeEach, describe, expect, test } from "bun:test";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const ROOT = join(import.meta.dir, "..", "..");
const PUT = join(ROOT, "deploy", "bin", "release-put");
const PUBLIC = "https://releases.example.test";
const SECRET = "synthetic-secret-that-must-not-show";

const FAKE_AWS = `#!/bin/sh
op=$2; shift 2
key=; body=; out=
while [ $# -gt 0 ]; do
  case $1 in
    --key) key=$2; shift 2 ;;
    --body) body=$2; shift 2 ;;
    --endpoint-url|--bucket|--content-type|--cache-control) shift 2 ;;
    *) out=$1; shift ;;
  esac
done
echo "$op $key" >> "$FAKE_LOG"
case $op in
  head-object) [ -f "$FAKE_BUCKET/$key" ] ;;
  get-object) cp "$FAKE_BUCKET/$key" "$out" ;;
  put-object) mkdir -p "$(dirname "$FAKE_BUCKET/$key")" && cp "$body" "$FAKE_BUCKET/$key" ;;
  *) exit 9 ;;
esac
`;
// The public address gives what the bucket holds, or other bytes when FAKE_PUBLIC_WRONG is set.
const FAKE_CURL = `#!/bin/sh
out=; url=
while [ $# -gt 0 ]; do
  case $1 in
    -o) out=$2; shift 2 ;;
    --retry) shift 2 ;;
    -*) shift ;;
    *) url=$1; shift ;;
  esac
done
key=\${url#"$RELEASES_PUBLIC/"}
if [ -n "\${FAKE_PUBLIC_WRONG:-}" ]; then echo other > "$out"; else cp "$FAKE_BUCKET/$key" "$out"; fi
`;

let folder = "";
let bucket = "";
let release = "";

function tool(name: string, body: string): void {
  const path = join(folder, "fakes", name);
  writeFileSync(path, body);
  chmodSync(path, 0o755);
}

beforeEach(() => {
  folder = mkdtempSync(join(tmpdir(), "release-put-"));
  bucket = join(folder, "bucket");
  release = join(folder, "release");
  mkdirSync(join(folder, "fakes"));
  mkdirSync(bucket);
  mkdirSync(release);
  tool("aws", FAKE_AWS);
  tool("curl", FAKE_CURL);
  for (const name of ["anima-daemon", "anima-link", "release-record.json.sig", "release-record.json"]) {
    writeFileSync(join(release, name), `the bytes of ${name}\n`);
  }
});

afterEach(() => {
  rmSync(folder, { recursive: true, force: true });
});

function run(args: string[], extra: Record<string, string> = {}): { code: number; out: string; log: string[] } {
  const env = {
    PATH: `${join(folder, "fakes")}:${process.env["PATH"] ?? "/usr/bin:/bin"}`,
    RELEASES_ENDPOINT: "https://endpoint.example.test",
    RELEASES_BUCKET: "anima-releases",
    RELEASES_PUBLIC: PUBLIC,
    AWS_SECRET_ACCESS_KEY: SECRET,
    FAKE_BUCKET: bucket,
    FAKE_LOG: join(folder, "log"),
    ...extra,
  };
  const result = Bun.spawnSync(["/bin/sh", PUT, ...args], { env, stdout: "pipe", stderr: "pipe" });
  const logPath = join(folder, "log");
  const log = existsSync(logPath) ? readFileSync(logPath, "utf8").trim().split("\n") : [];
  return { code: result.exitCode, out: result.stdout.toString() + result.stderr.toString(), log };
}

const puts = (log: string[]): string[] => log.filter((line) => line.startsWith("put-object ")).map((line) => line.slice("put-object ".length));
const held = (key: string): string => readFileSync(join(bucket, key), "utf8");
const ORDER = ["anima-daemon", "anima-link", "release-record.json.sig", "release-record.json"].map((name) => `linux-x86_64/0.9.3/${name}`);

describe.skipIf(process.platform === "win32")("release-put daemon (ROL-005)", () => {
  test("ROL-005 it puts the two programs, then the signature, then the record last", () => {
    const result = run(["daemon", release, "linux-x86_64", "0.9.3"]);
    expect(result.code).toBe(0);
    expect(puts(result.log)).toEqual(ORDER);
    expect(held("linux-x86_64/0.9.3/release-record.json")).toBe("the bytes of release-record.json\n");
    expect(result.out).not.toContain(SECRET);
  });

  test("a file that the bucket holds with the same bytes stays, and the next files go", () => {
    mkdirSync(join(bucket, "linux-x86_64", "0.9.3"), { recursive: true });
    writeFileSync(join(bucket, ORDER[0] ?? ""), "the bytes of anima-daemon\n");
    const result = run(["daemon", release, "linux-x86_64", "0.9.3"]);
    expect(result.code).toBe(0);
    expect(puts(result.log)).toEqual(ORDER.slice(1));
    expect(result.out).toContain("linux-x86_64/0.9.3/anima-daemon is there with the same bytes");
  });

  test("a file that the bucket holds with other bytes stops it: nothing is overwritten and no record goes", () => {
    mkdirSync(join(bucket, "linux-x86_64", "0.9.3"), { recursive: true });
    writeFileSync(join(bucket, ORDER[1] ?? ""), "older bytes\n");
    const result = run(["daemon", release, "linux-x86_64", "0.9.3"]);
    expect(result.code).not.toBe(0);
    expect(result.out).toContain("the bucket holds linux-x86_64/0.9.3/anima-link with other bytes");
    expect(held(ORDER[1] ?? "")).toBe("older bytes\n");
    expect(existsSync(join(bucket, ORDER[3] ?? ""))).toBe(false);
  });

  test("a missing file stops it before the first put", () => {
    rmSync(join(release, "release-record.json.sig"));
    const result = run(["daemon", release, "linux-x86_64", "0.9.3"]);
    expect(result.code).not.toBe(0);
    expect(puts(result.log)).toEqual([]);
    expect(result.out).toContain("release-record.json.sig is not there; nothing is put");
  });

  test("a public address that does not give the bytes that were put stops it before the record", () => {
    const result = run(["daemon", release, "linux-x86_64", "0.9.3"], { FAKE_PUBLIC_WRONG: "1" });
    expect(result.code).not.toBe(0);
    expect(puts(result.log)).toEqual(ORDER.slice(0, 1));
    expect(existsSync(join(bucket, ORDER[3] ?? ""))).toBe(false);
  });

  test("a target with no daemon release, a version of a different form, or no bucket is refused", () => {
    expect(run(["daemon", release, "windows-x86_64", "0.9.3"]).code).not.toBe(0);
    expect(run(["daemon", release, "linux-x86_64", "0.9"]).code).not.toBe(0);
    expect(run(["daemon", release, "linux-x86_64", "0.9.3"], { RELEASES_BUCKET: "" }).code).not.toBe(0);
    expect(existsSync(join(folder, "log"))).toBe(false);
  });
});

describe.skipIf(process.platform === "win32")("release-put hosting (H33)", () => {
  const names = ["anima-applications", "anima-hosting-settings", "release-record.json.sig", "release-record.json"];

  test("it puts the two hosting programs and their own record, last, in the folder hosting", () => {
    for (const name of names.slice(0, 2)) writeFileSync(join(release, name), `the bytes of ${name}\n`);
    const result = run(["hosting", release, "linux-x86_64", "0.9.3"]);
    expect(result.code, result.out).toBe(0);
    expect(puts(result.log)).toEqual(names.map((name) => `linux-x86_64/0.9.3/hosting/${name}`));
  });

  test("a folder of the daemon is refused before the first put", () => {
    const result = run(["hosting", release, "linux-x86_64", "0.9.3"]);
    expect(result.code).not.toBe(0);
    expect(puts(result.log)).toEqual([]);
    expect(result.out).toContain("anima-applications is not there; nothing is put");
  });
});

describe.skipIf(process.platform === "win32")("release-put file (R-361)", () => {
  test("R-361 it puts one file at its key", () => {
    const script = join(folder, "anima-install.sh");
    writeFileSync(script, "#!/bin/sh\n");
    const result = run(["file", script, "install/0.9.3/anima-install.sh", "text/plain; charset=utf-8"]);
    expect(result.code).toBe(0);
    expect(puts(result.log)).toEqual(["install/0.9.3/anima-install.sh"]);
  });
});

describe.skipIf(process.platform === "win32")("the refusals of the build of the daemon alone (ROL-051)", () => {
  test("daemon-build refuses a version of a different form before it builds", () => {
    const result = Bun.spawnSync(["/bin/sh", join(ROOT, "deploy", "bin", "daemon-build"), "0.9", join(folder, "out"), join(folder, "hosting")], { stdout: "pipe", stderr: "pipe" });
    expect(result.exitCode).toBe(1);
    expect(result.stderr.toString()).toContain("the version is not like 0.9.23");
    expect(existsSync(join(folder, "out"))).toBe(false);
  });

  test("daemon-build asks link/build.sh for a target that it knows", () => {
    const named = /link\/build\.sh" (\S+)/.exec(readFileSync(join(ROOT, "deploy", "bin", "daemon-build"), "utf8"))?.[1];
    expect(named).toBe("linux-amd64");
    expect(readFileSync(join(ROOT, "link", "build.sh"), "utf8")).toContain(`  ${named}) targets=linux/amd64 ;;`);
  });
});
