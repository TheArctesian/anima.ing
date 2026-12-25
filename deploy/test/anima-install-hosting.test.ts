import { describe, expect, test } from "bun:test";
import { existsSync, statSync, writeFileSync } from "node:fs";
import { APPLICATIONS_SETUP, CODE, commands, DAEMON_INSTALL, daemonCopy, hostingCopies, hosts, install, installerFixtures, lines, linkHome, log, remove, removeAtTerminal, VERSION, write, wrongHosting } from "./anima-install.fixture";

installerFixtures();

describe.skipIf(process.platform === "win32")("the hosting programs of the one-line installation (H33)", () => {
  test("both go beside the daemon, and the setup runs at the terminal after the unit of the daemon", () => {
    const result = install(CODE, { answer: "no\n" });
    expect(result.code, result.err).toBe(0);
    for (const program of hostingCopies()) expect(statSync(program).mode & 0o777).toBe(0o755);
    const daemon = commands().filter((line) => line.startsWith("anima-daemon"));
    expect(daemon.slice(1)).toEqual([DAEMON_INSTALL, APPLICATIONS_SETUP]);
    expect(lines()).toContain("stdin terminal");
  });

  test("an install code from a pipe leaves the terminal to the setup", () => {
    const result = install(CODE, { pipedAtTerminal: true });
    expect(result.code, result.err).toBe(0);
    expect(commands()).toContain(APPLICATIONS_SETUP);
    expect(lines()).toContain("stdin terminal");
  });

  test.each([
    ["no terminal", {}, "there is no terminal", true],
    ["--no-hosting", { pipedAtTerminal: true, options: ["--no-hosting"] }, "the hosting setup was skipped", false],
  ])("with %s the programs are there and nothing is asked", (_name, change, said, command) => {
    const result = install(CODE, change);
    expect(result.code, result.err).toBe(0);
    for (const program of hostingCopies()) expect(existsSync(program)).toBe(true);
    expect(commands()).not.toContain(APPLICATIONS_SETUP);
    expect(result.err).toContain(said);
    expect(result.err.includes(`"${daemonCopy()}" applications on (it needs administrator rights)`)).toBe(command);
  });

  test("a setup that fails does not fail the installation", () => {
    const result = install(CODE, { pipedAtTerminal: true, env: { SETUP_EXIT: "1" } });
    expect(result.code, result.err).toBe(0);
    expect(result.err).toContain("the hosting setup did not finish");
    expect(result.err).toContain("applications on");
  });
});

describe.skipIf(process.platform === "win32")("the digests of the hosting programs (H33)", () => {
  test("a line of a release that has no hosting programs installs the daemon and says so", () => {
    const result = install(CODE, { hosting: [], pipedAtTerminal: true });
    expect(result.code, result.err).toBe(0);
    expect(existsSync(daemonCopy())).toBe(true);
    for (const program of hostingCopies()) expect(existsSync(program)).toBe(false);
    expect(commands()).not.toContain(APPLICATIONS_SETUP);
    // Its daemon does not know --no-hosting.
    expect(commands()).toContain("anima-daemon install");
    expect(result.err).toContain("this release has no hosting programs");
  });

  test("a program that is not the one of the line stops the run before anything is installed", () => {
    const result = install(CODE, { hosting: wrongHosting() });
    expect(result.code).toBe(1);
    expect(result.err).toContain(`anima-applications ${VERSION} is not the file of the line: its SHA-256 differs`);
    expect(existsSync(daemonCopy())).toBe(false);
    expect(commands()).toEqual([]);
  });

  test("one digest without the other is refused before anything is downloaded", () => {
    const result = install(CODE, { hosting: ["--applications-sha256", "a".repeat(64)] });
    expect(result.code).toBe(1);
    expect(result.err).toContain("a SHA-256 is not 64 small hex characters");
    expect(existsSync(linkHome())).toBe(false);
  });
});

describe.skipIf(process.platform === "win32")("the removal of the hosting programs (H33)", () => {
  test("--remove takes out the two programs that this script installed", () => {
    expect(install(CODE).code).toBe(0);
    writeFileSync(log, "");
    expect(remove().code).toBe(0);
    for (const program of hostingCopies()) expect(existsSync(program)).toBe(false);
  });

  test("--remove leaves the hosting programs that something else installed", () => {
    for (const program of hostingCopies()) write(program, "#!/bin/sh\n");
    expect(install(CODE, { hosting: [] }).code).toBe(0);
    expect(remove().code).toBe(0);
    for (const program of hostingCopies()) expect(existsSync(program)).toBe(true);
  });

  test("--remove turns hosting off at the terminal before the daemon goes", () => {
    expect(install(CODE).code).toBe(0);
    hosts();
    writeFileSync(log, "");
    const result = removeAtTerminal();
    expect(result.code, result.err).toBe(0);
    const daemon = commands().filter((line) => line.startsWith("anima-daemon"));
    expect(daemon.indexOf("anima-daemon applications off")).toBeGreaterThan(-1);
    expect(daemon.indexOf("anima-daemon applications off")).toBeLessThan(daemon.indexOf("anima-daemon uninstall"));
    expect(result.err).not.toContain("still hosts");
  });

  test.each([
    ["no terminal", remove],
    ["no password", () => removeAtTerminal({ NO_PASSWORD: "1" })],
  ])("with %s --remove prints the commands that turn hosting off, and removes the rest", (_name, removed) => {
    expect(install(CODE).code).toBe(0);
    hosts();
    const result = removed();
    expect(result.code, result.err).toBe(0);
    expect(result.err).toContain("still hosts applications");
    expect(result.err).toContain(process.platform === "darwin" ? "sudo launchctl bootout system/ing.anima.applications" : "sudo systemctl disable --now anima-applications.service");
    expect(existsSync(daemonCopy())).toBe(false);
  });
});
