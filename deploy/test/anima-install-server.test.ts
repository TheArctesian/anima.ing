import { describe, expect, test } from "bun:test";
import { mkdirSync, readdirSync, rmSync, symlinkSync } from "node:fs";
import { commands, daemonCopy, hostFor, hostingCopies, installerFixtures, lines, rootFolder, serverFixture, write } from "./anima-install.fixture";

installerFixtures();

const SETUP = "anima-daemon applications setup --user 1001";
const setups = (): string[] => commands().filter((line) => line.startsWith("anima-daemon"));

describe.skipIf(process.platform === "win32")("root turns hosting on for the user of a server (--host-for, H33)", () => {
  test("it runs a copy of its own, with both hosting programs beside it, and then removes it", () => {
    serverFixture();
    const result = hostFor();
    expect(result.code, result.err).toBe(0);
    expect(setups()).toEqual([SETUP]);
    const ran = lines().find((line) => line.startsWith("stdin folder ")) ?? "";
    expect(ran).toContain(`stdin folder ${rootFolder()}/anima-host.`);
    expect(ran).toEndWith(" anima-applications anima-daemon anima-hosting-settings ");
    expect(readdirSync(rootFolder())).toEqual([]);
  });

  test("the user, not root, reads each program", () => {
    serverFixture();
    expect(hostFor().code).toBe(0);
    const reads = commands().filter((line) => line.startsWith("runuser"));
    expect(reads).toEqual([daemonCopy(), ...hostingCopies()].map((file) => `runuser -u anima -- head -c 268435456 ${file}`));
  });

  test.each([0, 1, 2])("a changed program (%i) stops it before anything runs, and leaves no copy", (index) => {
    serverFixture();
    write([daemonCopy(), ...hostingCopies()][index] ?? "", "#!/bin/sh\necho changed-by-the-user\n");
    const result = hostFor();
    expect(result.code).toBe(1);
    expect(result.err).toContain("its SHA-256 differs");
    expect(result.out + result.err).not.toContain("changed-by-the-user");
    expect(setups()).toEqual([]);
    expect(readdirSync(rootFolder())).toEqual([]);
  });

  test("a link to another file or a folder in place of a program stops it", () => {
    for (const put of [(): void => { symlinkSync("/etc/hosts", daemonCopy()); }, (): void => { mkdirSync(daemonCopy()); }]) {
      rmSync(rootFolder(), { recursive: true, force: true });
      serverFixture();
      rmSync(daemonCopy());
      put();
      const result = hostFor();
      expect(result.code).toBe(1);
      expect(result.out + result.err).not.toContain("localhost");
      expect(setups()).toEqual([]);
      rmSync(daemonCopy(), { recursive: true });
    }
  });

  test("a setup that fails gives a failure, and leaves no copy", () => {
    serverFixture();
    const result = hostFor("anima", { SETUP_EXIT: "1" });
    expect(result.code).toBe(1);
    expect(result.err).toContain("the hosting setup did not finish");
    expect(readdirSync(rootFolder())).toEqual([]);
  });

  test("a user who is not root, an unknown user and a name of a different form are refused", () => {
    serverFixture("1001");
    expect(hostFor().err).toContain("only for root");
    rmSync(rootFolder(), { recursive: true });
    serverFixture();
    expect(hostFor("nobody-here").err).toContain("there is no user nobody-here");
    expect(hostFor("../anima").err).toContain("not the name of a user");
    expect(commands()).toEqual([]);
    expect(readdirSync(rootFolder())).toEqual([]);
  });
});
