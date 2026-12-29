import { afterAll, expect, test } from "bun:test";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const room = mkdtempSync(join(tmpdir(), "anima-setup-"));
afterAll(() => rmSync(room, { recursive: true, force: true }));
const setup = readFileSync(join(import.meta.dir, "../bin/anima-setup"), "utf8");

function fixture() {
  const home = mkdtempSync(join(room, "user-"));
  const bundle = join(home, "bundle");
  mkdirSync(bundle);
  writeFileSync(join(bundle, "anima-setup"), setup);
  for (const name of ["anima", "anima-link", "anima-daemon"]) {
    writeFileSync(join(bundle, name), `#!/bin/sh
[ -z "\${ANIMA_TOKEN:-}" ] || exit 81
[ -z "\${ANIMA_HUB:-}" ] || exit 82
printf '%s\\n' "$*" >> "$HOME/calls"
exit 0
`);
    chmodSync(join(bundle, name), 0o755);
  }
  const path = join(home, "tools");
  mkdirSync(path);
  writeFileSync(join(path, "id"), '#!/bin/sh\ncase "$1" in -u) echo 1001 ;; -un) echo test-user ;; esac\n', { mode: 0o755 });
  // The person may already let their services run, or an administrator must allow it.
  writeFileSync(join(path, "loginctl"), '#!/bin/sh\ncase "$*" in *show-user*) echo no ;; *) exit 1 ;; esac\n', { mode: 0o755 });
  writeFileSync(join(path, "uname"), '#!/bin/sh\nprintf "%s\\n" Linux\n', { mode: 0o755 });
  return home;
}

function run(args: string[], home = fixture()) {
  // Let sh use its own path syntax, including when it runs under MSYS.
  const result = Bun.spawnSync(["sh", "-c", 'export HOME="$PWD" XDG_CONFIG_HOME="$PWD/config" PATH="$PWD/tools:$PATH"; exec sh ./bundle/anima-setup "$@"', "anima-setup", ...args], {
    cwd: home,
    env: { ...process.env, ANIMA_DAEMON_HOME: "", ANIMA_TOKEN: "synthetic-token-must-not-be-used", ANIMA_HUB: "https://wrong.invalid" },
    stdout: "pipe", stderr: "pipe",
  });
  return { home, result, calls: existsSync(join(home, "calls")) ? readFileSync(join(home, "calls"), "utf8") : "" };
}

test("first setup installs, then adds the computer by one approval and no sign-in", () => {
  const { home, result, calls } = run(["--computer", "Build VPS", "--enable-linger"]);
  const said = result.stderr.toString();
  expect(result.exitCode, said).toBe(0);
  for (const name of ["anima", "anima-link", "anima-daemon"]) expect(existsSync(join(home, ".local/bin", name))).toBe(true);
  expect(calls).toBe("daemon install --hosted --computer Build VPS\n");
  expect(said).not.toContain("synthetic-token");
  // A refused lingering leaves the computer added, and says what an administrator runs.
  expect(said).toContain("sudo loginctl enable-linger test-user");
});

test("a second run on an added computer updates the programs and asks for no approval, and leaves the daemon of the application alone", () => {
  const home = fixture();
  mkdirSync(join(home, "config/anima-daemon"), { recursive: true });
  writeFileSync(join(home, "config/anima-daemon/daemon.json"), "{}");
  const other = run([], home);
  expect([other.result.exitCode, other.calls]).toEqual([1, ""]);

  mkdirSync(join(home, "config/anima/hosted"), { recursive: true });
  writeFileSync(join(home, "config/anima/hosted/joined"), "1");
  const { result, calls } = run([], home);
  expect(result.exitCode, result.stderr.toString()).toBe(0);
  expect(calls).toBe("install --no-hosting\n");
});

test("CLI-only setup installs programs without approval or device enrolment", () => {
  const { home, result, calls } = run(["--cli-only"]);
  expect(result.exitCode, result.stderr.toString()).toBe(0);
  expect(existsSync(join(home, ".local/bin/anima"))).toBe(true);
  expect(calls).toBe("");
});
