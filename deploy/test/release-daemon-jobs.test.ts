// Task U2; ROL-002 to ROL-005, ROL-051, R-897; HM-T33, R-361.
import { describe, expect, test } from "bun:test";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";

import { ownCondition } from "./release-waits.ts";

interface Step {
  name?: string;
  uses?: string;
  run?: string;
  env?: Record<string, string>;
  with?: Record<string, string>;
}
interface Job {
  needs?: string | string[];
  if?: string;
  environment?: string;
  "runs-on"?: string;
  outputs?: Record<string, string>;
  steps: Step[];
}

const ROOT = join(import.meta.dir, "..", "..");
const RAW = readFileSync(join(ROOT, ".github", "workflows", "release.yml"), "utf8");
const jobs = (Bun.YAML.parse(RAW) as { jobs: Record<string, Job> }).jobs;

function job(name: string): Job {
  const found = jobs[name];
  if (found === undefined) throw new Error(`the workflow has no job ${name}`);
  return found;
}
const needs = (name: string): string[] => [job(name).needs ?? []].flat();
const text = (name: string): string => job(name).steps.map((step) => step.run ?? "").join("\n");
function waitsFor(name: string): Set<string> {
  const all = new Set<string>();
  const queue = needs(name);
  for (let next = queue.pop(); next !== undefined; next = queue.pop()) {
    if (all.has(next)) continue;
    all.add(next);
    queue.push(...needs(next));
  }
  return all;
}
const PUBLIC = "github.event_name == 'push' && github.ref == 'refs/heads/main' && vars.ANIMA_PUBLIC_RELEASES == 'on'";
// The jobs of a desktop application and of the other platforms, which the Linux daemon must not wait for.
const DESKTOP = ["macos", "linux", "windows", "gates", "gates-macos", "gates-windows", "sign", "publish", "daemon-darwin", "record-darwin"];

describe("the daemon of linux-x86_64 in a release", () => {
  test("ROL-002 R-897 it waits for no desktop build and no other platform, from its build to the bucket", () => {
    for (const name of ["daemon-linux", "record-linux", "daemon-publish-linux"]) {
      for (const other of DESKTOP) expect(waitsFor(name).has(other)).toBe(false);
    }
    expect(needs("daemon-linux")).toEqual(["commit"]);
    expect(job("daemon-linux").if).toBe("needs.commit.outputs.release == 'true'");
  });

  test("ROL-051 R-897 it is built from the release commit with the release version, on the system of the AppImage", () => {
    expect(job("daemon-linux")["runs-on"]).toBe("ubuntu-22.04");
    expect(job("linux")["runs-on"]).toContain("'ubuntu-22.04'");
    const run = text("daemon-linux");
    expect(run).toContain('sh deploy/bin/daemon-build "$VERSION" daemon/linux-x86_64 daemon/hosting/linux-x86_64');
    expect(job("daemon-linux").environment).toBeUndefined();
    expect(Object.keys(job("daemon-linux").outputs ?? {}).sort()).toEqual(["applications_linux_sha256", "install_sha256", "link_linux_sha256", "linux_sha256", "settings_linux_sha256"]);
  });

  test("R-190 R-173 its record is signed in the environment of the key after the Linux gates, or full staging qualification", () => {
    expect(needs("record-linux")).toEqual(["commit", "gates-linux", "tool", "daemon-linux"]);
    expect(ownCondition(job("record-linux").if, needs("record-linux"))).toBe("");
    expect(job("record-linux").if).toContain("(needs.gates-linux.result == 'success' || needs.commit.outputs.gated == 'true')");
    expect(job("record-linux").environment).toBe("release-sign");
  });

  test("ROL-005 it is public only for a push to main with the switch on, and the record comes last", () => {
    expect(needs("daemon-publish-linux")).toEqual(["commit", "bucket", "tool", "daemon-linux", "record-linux"]);
    expect(ownCondition(job("daemon-publish-linux").if, needs("daemon-publish-linux"))).toBe(PUBLIC);
    const run = text("daemon-publish-linux");
    expect(run).toContain('sh tool/release-put daemon daemon/linux-x86_64 linux-x86_64 "$VERSION"');
    expect(run.indexOf("sha256sum --check --strict")).toBeLessThan(run.indexOf("release-put daemon"));
  });
});

describe("the daemon of darwin-universal in a release", () => {
  test("ROL-002 its files are the programs that the job `macos` put in the signed application; the job builds nothing", () => {
    expect(needs("daemon-darwin")).toEqual(["commit", "macos"]);
    const run = text("daemon-darwin");
    expect(run).toContain('tar -xzf macos/Anima.app.tar.gz -C work/mac "Anima.ing.app/Contents/MacOS/$program"');
    expect(run).toContain("Mach-O universal binary with 2 architectures");
    expect(run).not.toMatch(/(^|[\s;&|(])(cargo|bun|go|git) /);
    expect(Object.keys(job("daemon-darwin").outputs ?? {}).sort()).toEqual(["applications_macos_sha256", "link_macos_sha256", "macos_sha256", "settings_macos_sha256"]);
  });

  test("R-190 its record waits for the Linux and the Mac gates, and for no Linux or Windows desktop build", () => {
    expect(needs("record-darwin")).toEqual(["commit", "gates-linux", "gates-macos", "tool", "daemon-darwin"]);
    expect(ownCondition(job("record-darwin").if, needs("record-darwin"))).toBe("");
    for (const other of ["linux", "windows", "gates-windows", "sign", "publish"]) expect(waitsFor("record-darwin").has(other)).toBe(false);
  });

  test("R-361 the install script goes last, after the daemon of both targets is public", () => {
    expect(needs("daemon-publish-darwin")).toEqual(["commit", "bucket", "tool", "daemon-darwin", "record-darwin", "daemon-linux", "daemon-publish-linux"]);
    expect(ownCondition(job("daemon-publish-darwin").if, needs("daemon-publish-darwin"))).toBe(PUBLIC);
    const run = text("daemon-publish-darwin");
    const record = run.indexOf('sh tool/release-put daemon daemon/darwin-universal darwin-universal "$VERSION"');
    const script = run.indexOf('sh tool/release-put file linux/install/anima-install.sh "install/$VERSION/anima-install.sh" "text/plain; charset=utf-8"');
    expect(record).toBeGreaterThan(0);
    expect(script).toBeGreaterThan(record);
    expect(run).toContain('echo "$INSTALL_SHA256  linux/install/anima-install.sh"');
  });
});

describe("the record and its check (ROL-003, ROL-004, ROL-010, R-173)", () => {
  test("each record job compares the programs with the digests of their jobs before the step with the key", () => {
    for (const [name, target] of [["record-linux", "linux-x86_64"], ["record-darwin", "darwin-universal"]] as const) {
      const steps = job(name).steps;
      const compare = steps.findIndex((step) => (step.run ?? "").includes("sha256sum --check --strict"));
      const key = steps.findIndex((step) => JSON.stringify(step.env ?? {}).includes("secrets.TAURI_SIGNING_PRIVATE_KEY"));
      expect(compare).toBeGreaterThanOrEqual(0);
      expect(key).toBeGreaterThan(compare);
      expect(steps[compare]?.run).toContain(`daemon/${target}/anima-daemon`);
      expect(steps[compare]?.run).toContain(`daemon/${target}/anima-link`);
      expect(steps[key]?.run).toContain(`tool/anima-hub release record ${target} "$VERSION" daemon/${target}`);
      expect(steps[key]?.env).toMatchObject({
        ANIMA_RELEASE_COMMIT: "${{ needs.commit.outputs.sha }}",
        ANIMA_RELEASE_REPLACES_FROM: "${{ needs.commit.outputs.replaces_from }}",
        SOURCE_DATE_EPOCH: "${{ needs.commit.outputs.time }}",
      });
      expect(Object.keys(job(name).outputs ?? {}).sort()).toEqual(["hosting_record_sha256", "hosting_signature_sha256", "record_sha256", "signature_sha256"]);
    }
  });

  test("the job `sign` signs only the desktop files", () => {
    expect(needs("sign")).not.toContain("daemon-linux");
    expect(needs("sign")).not.toContain("daemon-darwin");
    expect(text("sign")).not.toContain("release record");
  });

  test("each publish job checks the put script, the programs, the record and its signature against their digests", () => {
    for (const [name, target] of [["daemon-publish-linux", "linux-x86_64"], ["daemon-publish-darwin", "darwin-universal"]] as const) {
      const run = text(name);
      for (const file of ["tool/release-put", `daemon/${target}/anima-daemon`, `daemon/${target}/anima-link`, `daemon/${target}/release-record.json`, `daemon/${target}/release-record.json.sig`]) {
        expect(run).toContain(`  ${file}"`);
      }
      expect(run).not.toMatch(/delete-object|copy-object|latest\.json/);
    }
    expect(Object.keys(job("tool").outputs ?? {}).sort()).toEqual(["put_sha256", "sha256"]);
    expect(text("tool")).toContain("cp deploy/bin/release-put tool/release-put");
  });

  test("ROL-041 the lowest version that a release can replace is one line of the repository, read by the first job", () => {
    const value = readFileSync(join(ROOT, "deploy", "release", "replaces-from"), "utf8")
      .split("\n")
      .filter((line) => line !== "" && !line.startsWith("#"));
    expect(value).toEqual(["0.0.0"]);
    expect(text("commit")).toContain("grep -v '^#' deploy/release/replaces-from");
    expect(text("commit")).toContain('echo "replaces_from=$replaces_from"');
  });
});

describe("the hosting programs in a release (H33)", () => {
  const TARGETS = [["record-linux", "daemon-publish-linux", "linux-x86_64"], ["record-darwin", "daemon-publish-darwin", "darwin-universal"]] as const;
  const PROGRAMS = ["anima-applications", "anima-hosting-settings"];

  test("they have a signed record of their own, which a daemon of before them never reads", () => {
    for (const [record, , target] of TARGETS) {
      const run = text(record);
      expect(run).toContain(`tool/anima-hub release record ${target} "$VERSION" daemon/hosting/${target}`);
      for (const program of PROGRAMS) {
        expect(run).toContain(`  daemon/hosting/${target}/${program}"`);
        expect(run).not.toContain(` daemon/${target}/${program}`);
      }
    }
  });

  test("their files are checked against their digests and are public before the record of the daemon", () => {
    for (const [, publish, target] of TARGETS) {
      const run = text(publish);
      for (const file of [...PROGRAMS, "release-record.json", "release-record.json.sig"]) {
        expect(run).toContain(`  daemon/hosting/${target}/${file}"`);
      }
      const check = run.indexOf(`release check-record ${target} "$VERSION" daemon/hosting/${target}`);
      const put = run.indexOf(`release-put hosting daemon/hosting/${target} ${target} "$VERSION"`);
      expect(check).toBeGreaterThan(0);
      expect(put).toBeGreaterThan(check);
      expect(run.indexOf(`release-put daemon daemon/${target}`)).toBeGreaterThan(put);
    }
  });
});

describe("the one-line install in a release", () => {
  test("R-361 the install script is the file of the release commit, outside the folders that a record lists", () => {
    const checkout = job("daemon-linux").steps.find((step) => (step.uses ?? "").startsWith("actions/checkout@"));
    expect(checkout?.with).toMatchObject({ ref: "${{ needs.commit.outputs.sha }}", "persist-credentials": false });
    const run = text("daemon-linux");
    expect(run).toContain("cp deploy/bin/anima-install daemon/install/anima-install.sh");
    expect(text("record-linux")).not.toContain("daemon/install");
  });
});

// The Ubuntu packages that each crate of a system library needs to build on ubuntu-22.04 (task U2;
// ROL-051). A crate that is not here fails the test below: name its packages here, and install them
// in each job that runs deploy/bin/daemon-build.
const SYSTEM_PACKAGES: Record<string, string[]> = {
  // The key store of anima-cli (keyring, dbus-secret-service), which the daemon depends on.
  "libdbus-sys": ["libdbus-1-dev", "pkg-config"],
  // Rust only.
  "linux-raw-sys": [],
  // It links only on macOS. On a Mac, cargo lists it for the proc-macros of sqlx, which build for the Mac.
  "core-foundation-sys": [],
};

/** The crates with a name that ends in `-sys` that `program` builds for linux-x86_64. */
function systemCrates(program: string): string[] {
  const argv = ["cargo", "tree", "--locked", "--package", program, "--target", "x86_64-unknown-linux-gnu", "--edges", "normal,build", "--prefix", "none", "--format", "{p}"];
  const ran = Bun.spawnSync(argv, { cwd: ROOT, stdout: "pipe", stderr: "pipe" });
  if (ran.exitCode !== 0) throw new Error(`cargo tree failed: ${ran.stderr.toString()}`);
  const names = ran.stdout.toString().split("\n").map((line) => line.split(" ")[0] ?? "");
  return [...new Set(names.filter((name) => name.endsWith("-sys")))].sort();
}

interface DaemonBuild {
  label: string;
  steps: Step[];
  programs: string[];
}

/** Each job of each workflow that runs deploy/bin/daemon-build, with the Rust programs that it builds. */
function daemonBuilds(): DaemonBuild[] {
  const folder = join(ROOT, ".github", "workflows");
  return readdirSync(folder)
    .filter((file) => file.endsWith(".yml"))
    .flatMap((file) => {
      const all = (Bun.YAML.parse(readFileSync(join(folder, file), "utf8")) as { jobs?: Record<string, { steps?: Step[] }> }).jobs ?? {};
      return Object.entries(all).flatMap(([name, found]) => {
        const steps = found.steps ?? [];
        const run = steps.map((step) => step.run ?? "").join("\n");
        if (!run.includes("deploy/bin/daemon-build")) return [];
        const others = [...run.matchAll(/cargo build [^\n]*--package (\S+)/g)].map((match) => match[1] ?? "");
        return [{ label: `${file} ${name}`, steps, programs: ["anima-daemon", "anima-applications", ...others] }];
      });
    });
}

describe("the system packages of a daemon build (task U2, ROL-051)", () => {
  const builds = daemonBuilds();

  test("the release and the nightly build the daemon, each in a job of its own", () => {
    expect(builds.map((build) => build.label).sort()).toEqual(["nightly.yml daemon", "release.yml daemon-linux"]);
  });

  test.skipIf(Bun.which("cargo") === null)(
    "each job installs the Ubuntu packages of each system library that it builds, before the build",
    () => {
      for (const build of builds) {
        const crates = [...new Set(build.programs.flatMap(systemCrates))];
        const unnamed = crates.filter((name) => !(name in SYSTEM_PACKAGES));
        expect({ job: build.label, unnamed }).toEqual({ job: build.label, unnamed: [] });
        const at = build.steps.findIndex((step) => (step.run ?? "").includes("deploy/bin/daemon-build"));
        const before = build.steps.slice(0, at).map((step) => step.run ?? "").join("\n");
        const installed = (before.match(/apt-get install [^\n]*/g) ?? []).join(" ").split(/\s+/);
        const missing = crates.flatMap((name) => SYSTEM_PACKAGES[name] ?? []).filter((name) => !installed.includes(name));
        expect({ job: build.label, missing }).toEqual({ job: build.label, missing: [] });
      }
    },
    120_000,
  );
});
