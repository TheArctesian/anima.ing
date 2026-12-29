import { afterAll, describe, expect, test } from "bun:test";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const room = mkdtempSync(join(tmpdir(), "anima-setup-"));
afterAll(() => rmSync(room, { recursive: true, force: true }));
const setup = readFileSync(join(import.meta.dir, "../bin/anima-setup"), "utf8");
const PROGRAMS = ["anima", "anima-link", "anima-daemon", "anima-applications", "anima-hosting-settings"];

/** The link of this command line, when the configuration folder of the user is `config`. */
const HERE = "unix:~/config/anima/hosted/link.sock";

/** A user with the bundle. `hub` is what the daemon reports to, with `~` for the home folder. */
function fixture(hub = "") {
  const home = mkdtempSync(join(room, "user-"));
  const bundle = join(home, "bundle");
  mkdirSync(bundle);
  writeFileSync(join(home, "hub"), hub);
  writeFileSync(join(bundle, "anima-setup"), setup);
  for (const name of PROGRAMS) {
    writeFileSync(join(bundle, name), `#!/bin/sh
[ -z "\${ANIMA_TOKEN:-}" ] || exit 81
[ -z "\${ANIMA_HUB:-}" ] || exit 82
if [ "$*" = hub ]; then
    sed "s:~:$HOME:" "$HOME/hub"
    exit 0
fi
printf '%s\\n' "\${ANIMA_INSTALL_CODE:+with \$ANIMA_INSTALL_CODE: }$*" >> "$HOME/calls"
exit 0
`);
    chmodSync(join(bundle, name), 0o755);
  }
  const path = join(home, "tools");
  mkdirSync(path);
  writeFileSync(join(path, "id"), '#!/bin/sh\ncase "$1" in -u) echo 1001 ;; -un) echo test-user ;; esac\n', { mode: 0o755 });
  // This user may not let their services run after a logout: an administrator must allow it.
  writeFileSync(join(path, "loginctl"), '#!/bin/sh\ncase "$*" in *show-user*) echo no ;; *) exit 1 ;; esac\n', { mode: 0o755 });
  writeFileSync(join(path, "systemctl"), '#!/bin/sh\nprintf "systemctl %s\\n" "$*" >> "$HOME/calls"\n', { mode: 0o755 });
  writeFileSync(join(path, "uname"), '#!/bin/sh\nprintf "%s\\n" Linux\n', { mode: 0o755 });
  return home;
}

function run(args: string[], home = fixture(), code = "", config = "$PWD/config") {
  // Let sh use its own path syntax, including when it runs under MSYS.
  const result = Bun.spawnSync(["sh", "-c", `export HOME="$PWD" XDG_CONFIG_HOME="${config}" PATH="$PWD/tools:$PATH"; exec sh ./bundle/anima-setup "$@"`, "anima-setup", ...args], {
    cwd: home,
    env: { ...process.env, ANIMA_TOKEN: "synthetic-token-must-not-be-used", ANIMA_HUB: "https://wrong.invalid", ANIMA_INSTALL_CODE: code },
    stdout: "pipe", stderr: "pipe",
  });
  const calls = existsSync(join(home, "calls")) ? readFileSync(join(home, "calls"), "utf8") : "";
  const installed = PROGRAMS.filter((name) => existsSync(join(home, ".local/bin", name)));
  return { exitCode: result.exitCode, said: result.stderr.toString(), calls, installed };
}

describe("a computer that is not in Anima", () => {
  test("gets every program, then one approval and no sign-in", () => {
    const { exitCode, said, calls, installed } = run(["--computer", "Build VPS"]);
    expect(exitCode, said).toBe(0);
    expect(installed).toEqual(PROGRAMS);
    expect(calls).toBe("daemon install --hosted --computer Build VPS\n");
    expect(said).not.toContain("synthetic-token");
    expect(said).toContain("sudo loginctl enable-linger test-user");
  });

  test("passes on that Anima may start no Code sessions there", () => {
    expect(run(["--computer", "b", "--no-remote-code"]).calls).toBe("daemon install --hosted --computer b --no-remote-code\n");
  });

  test("is added when --enable-linger is refused, and the refusal is an error", () => {
    const { exitCode, said, calls } = run(["--computer", "b", "--enable-linger"]);
    expect(exitCode).toBe(1);
    expect(calls).toContain("daemon install --hosted");
    expect(said).toContain("under Devices as b");
    expect(said).toContain("sudo loginctl enable-linger test-user");
  });

  test("is added when no program may start from the folder of the bundle", () => {
    const home = fixture();
    // As on a computer whose /tmp is mounted noexec.
    for (const name of PROGRAMS) chmodSync(join(home, "bundle", name), 0o644);
    const { exitCode, said, calls } = run(["--computer", "b"], home);
    expect(exitCode, said).toBe(0);
    expect(calls).toBe("daemon install --hosted --computer b\n");
    expect(readdirSync(join(home, ".local/bin")).sort()).toEqual([...PROGRAMS].sort());
  });

  test("gets the programs alone with --cli-only", () => {
    const { exitCode, said, calls, installed } = run(["--cli-only"]);
    expect(exitCode, said).toBe(0);
    expect([installed, calls]).toEqual([PROGRAMS, ""]);
  });
});

describe("a computer whose person pasted a command with a one-time code", () => {
  const CODE = "anima-install.1.Q2xhaW0.anima-invite.1.Y29kZQ.hub";

  test("is added with the code, with no QR code and no name to choose", () => {
    const { exitCode, said, calls, installed } = run([], fixture(), CODE);
    expect(exitCode, said).toBe(0);
    expect(installed).toEqual(PROGRAMS);
    expect(calls).toBe(`with ${CODE}: daemon install\n`);
    expect(said).not.toContain("Q2xhaW0");
  });

  test("keeps the options beside the code", () => {
    expect(run(["--no-remote-code", "--again"], fixture(HERE), CODE).calls).toBe(`with ${CODE}: daemon install --no-remote-code --move\n`);
  });

  test("keeps its enrolment when it is in Anima already, and says that the code was not used", () => {
    const { exitCode, said, calls } = run([], fixture(HERE), CODE);
    expect(exitCode, said).toBe(0);
    expect(calls).not.toContain("daemon install");
    expect(said).toContain("The code of this command was not used.");
  });

  test("keeps the hub that it reports to", () => {
    const { exitCode, installed } = run([], fixture("https://hub.example"), CODE);
    expect([exitCode, installed]).toEqual([1, []]);
  });
});

describe("a computer that was added before", () => {
  test("gets the new programs in both services, asks for no approval, and says how to add it again", () => {
    const { exitCode, said, calls } = run([], fixture(HERE));
    expect(exitCode, said).toBe(0);
    expect(calls).toBe("systemctl --user restart anima-link.service\ninstall --no-hosting\n");
    expect(said).toContain("--again");
  });

  test.each([
    ["$PWD/config/", HERE],
    ["config", "unix:~/.config/anima/hosted/link.sock"],
  ])("is known when XDG_CONFIG_HOME is %s", (config, hub) => {
    const { exitCode, said, calls } = run([], fixture(hub), "", config);
    expect(exitCode, said).toBe(0);
    expect(calls).toContain("install --no-hosting");
  });

  test("takes --enable-linger on a second run", () => {
    const { exitCode, said } = run(["--enable-linger"], fixture(HERE));
    expect(exitCode).toBe(1);
    expect(said).toContain("--enable-linger was refused");
  });

  test("asks for a new approval with --again", () => {
    expect(run(["--again", "--computer", "b"], fixture(HERE)).calls).toBe("daemon install --hosted --computer b --move\n");
  });
});

describe("a computer that another installation looks after", () => {
  const link = "unix:/home/ada/.local/share/anima-link/daemon.sock";

  test.each([
    [link, []],
    [link, ["--again"]],
    ["http://127.0.0.1:8443", ["--again"]],
    ["https://hub.example", []],
  ])("keeps its programs: %s %p", (hub, args) => {
    const { exitCode, said, calls, installed } = run(args, fixture(hub));
    expect([exitCode, installed, calls]).toEqual([1, [], ""]);
    expect(said).toContain("Nothing was changed");
  });

  test("moves from a hub at an https address when the person says --again", () => {
    expect(run(["--again", "--computer", "b"], fixture("https://hub.example")).calls).toBe("daemon install --hosted --computer b --move\n");
  });

  test("gets only the command line with --cli-only", () => {
    const { exitCode, installed } = run(["--cli-only"], fixture(link));
    expect([exitCode, installed]).toEqual([0, ["anima"]]);
  });
});
