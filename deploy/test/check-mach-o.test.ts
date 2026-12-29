import { describe, expect, test } from "bun:test";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const MACH_O_CHECK = join(import.meta.dir, "..", "..", "apps", "desktop", "src-tauri", "check-mach-o.sh");

function adHocApp(programs: string[]): { folder: string; app: string } {
  const folder = mkdtempSync(join(tmpdir(), "anima-mach-o-"));
  const app = join(folder, "Anima.ing.app");
  const macos = join(app, "Contents", "MacOS");
  mkdirSync(macos, { recursive: true });
  const source = join(folder, "main.c");
  writeFileSync(source, "int main(void) { return 0; }\n");
  const built = join(folder, "program");
  const run = (argv: string[]): void => {
    const result = Bun.spawnSync(argv, { stdout: "ignore", stderr: "pipe" });
    if (result.exitCode !== 0) throw new Error(`${argv[0] ?? ""} failed: ${result.stderr.toString()}`);
  };
  run(["/usr/bin/cc", "-arch", "arm64", "-arch", "x86_64", "-o", built, source]);
  for (const program of programs) {
    writeFileSync(join(macos, program), readFileSync(built));
    chmodSync(join(macos, program), 0o755);
    run(["/usr/bin/codesign", "--force", "--sign", "-", join(macos, program)]);
  }
  return { folder, app };
}

function machOCheck(app: string): { exitCode: number; errors: string } {
  const result = Bun.spawnSync(["/bin/sh", MACH_O_CHECK, app, "ABCDE12345"], { stdout: "ignore", stderr: "pipe" });
  return { exitCode: result.exitCode, errors: result.stderr.toString() };
}

/** The programs of Manage applications are carried on a Mac too (H33, R-799). */
const MANAGE_APPLICATIONS = ["anima-applications", "anima-hosting-settings"];
const PROGRAMS = [
  "anima",
  "anima-applications",
  "anima-daemon",
  "anima-database",
  "anima-desktop",
  "anima-gateway",
  "anima-hosting-settings",
  "anima-hub",
  "anima-link",
  "anima-local-hub",
];

describe("the programs that check-mach-o.sh expects (H33)", () => {
  test("are each program of the application, with the two of Manage applications, and none has an entitlement", () => {
    const script = readFileSync(MACH_O_CHECK, "utf8");
    const listed = /^PROGRAMS="([^"]*)"$/m.exec(script)?.[1]?.split(" ");
    expect(listed).toEqual(PROGRAMS);
    expect(script).toContain('has an entitlement"');
    expect(script).toContain('[ "$count" -ge 11 ]');
  });

  test("permit the microphone, and only that, to the one program outside Contents/MacOS (VOC-041)", () => {
    const script = readFileSync(MACH_O_CHECK, "utf8");
    expect(PROGRAMS).not.toContain("anima-microphone");
    expect(script.match(/com\.apple\.security\.[a-z.-]+/g)).toEqual(["com.apple.security.device.audio-input"]);
    expect(script).toContain("Identifier=ing.anima.microphone");
  });
});

describe.skipIf(process.platform !== "darwin")("microphone-app.sh (VOC-041)", () => {
  test("makes an application with its own name, the hardened runtime and exactly the microphone right", () => {
    const { folder, app } = adHocApp(["anima-microphone"]);
    try {
      const script = join(MACH_O_CHECK, "..", "microphone-app.sh");
      const made = Bun.spawnSync(["/bin/sh", script, join(app, "Contents", "MacOS", "anima-microphone"), folder, "0.1.0"], { stdout: "ignore", stderr: "pipe" });
      expect(made.exitCode).toBe(0);
      const shown = Bun.spawnSync(["/usr/bin/codesign", "-d", "--verbose=2", "--entitlements", "-", "--xml", join(folder, "AnimaMicrophone.app")], { stdout: "pipe", stderr: "pipe" });
      expect(shown.stderr.toString()).toContain("Identifier=ing.anima.microphone\n");
      expect(shown.stderr.toString()).toMatch(/flags=0x[0-9a-f]+\(adhoc,runtime\)/);
      expect(shown.stdout.toString().match(/<key>[^<]*/g)).toEqual(["<key>com.apple.security.device.audio-input"]);
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  });
});

describe.skipIf(process.platform !== "darwin")("check-mach-o.sh (UPD-011)", () => {
  test("an application whose programs have an ad hoc signature is refused", () => {
    const { folder, app } = adHocApp(PROGRAMS);
    try {
      const result = machOCheck(app);
      expect(result.exitCode).toBe(1);
      expect(result.errors).toContain("check-mach-o:");
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  });

  test("an application without the programs of Manage applications is refused by its name", () => {
    const { folder, app } = adHocApp(PROGRAMS.filter((program) => !MANAGE_APPLICATIONS.includes(program)));
    try {
      const result = machOCheck(app);
      expect(result.exitCode).toBe(1);
      expect(result.errors).toContain("Contents/MacOS holds");
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  });

  test("an application with a program that a release does not carry is refused by its name", () => {
    const { folder, app } = adHocApp([...PROGRAMS, "extra-program"]);
    try {
      const result = machOCheck(app);
      expect(result.exitCode).toBe(1);
      expect(result.errors).toContain("Contents/MacOS holds");
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  });
});
