// The token of the runner: one value in two files, made by make-secrets and checked by preflight
// (K12 Section 2.3, task TH214, SEC-004, LOG-007).
import { afterEach, describe, expect, test } from "bun:test";
import { chmodSync, mkdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { makeSecrets, newSecretsPath, read, removeScratchFolders } from "./make-secrets.ts";
import { GROUP, OWNER, RUNNER_TOKEN, preflight, secrets, withFolder, withPair, write } from "./preflight-fixture.ts";

afterEach(removeScratchFolders);

const TOKEN_ARGS = { args: ["--cloudflare-token-stdin"], stdin: "cf-token\n" };

describe.skipIf(process.platform === "win32")("make-secrets runner token (K12)", () => {
  test("K12 it makes one token of 32 random bytes in base64 and writes the same value to both files with mode 0440", async () => {
    const folder = newSecretsPath();
    const result = await makeSecrets(folder, TOKEN_ARGS);
    expect(result.exitCode).toBe(0);
    const hub = read(folder, "runner_token_hub");
    expect(hub).toMatch(/^[A-Za-z0-9+/]{43}=$/);
    expect(read(folder, "runner_token_runner")).toBe(hub);
    expect(hub).not.toBe(read(folder, "anima_key"));
    for (const name of ["runner_token_hub", "runner_token_runner"]) expect(statSync(join(folder, name)).mode & 0o777).toBe(0o440);
  });

  test("LOG-007 it prints no value of the token", async () => {
    const folder = newSecretsPath();
    const result = await makeSecrets(folder, TOKEN_ARGS);
    expect(result.output).not.toContain(read(folder, "runner_token_hub"));
    expect(result.output).toContain("made runner_token_hub");
    expect(result.output).toContain("made runner_token_runner");
  });

  test("K12 a second run changes nothing, and a missing file is made again with the value of the other", async () => {
    const folder = newSecretsPath();
    await makeSecrets(folder, TOKEN_ARGS);
    const before = read(folder, "runner_token_hub");
    rmSync(join(folder, "runner_token_runner"));
    const result = await makeSecrets(folder, TOKEN_ARGS);
    expect(result.exitCode).toBe(0);
    expect(read(folder, "runner_token_hub")).toBe(before);
    expect(read(folder, "runner_token_runner")).toBe(before);
  });

  test("K12 two files with different values are refused, and so is a value that is not 32 bytes in base64", async () => {
    const folder = newSecretsPath();
    await makeSecrets(folder, TOKEN_ARGS);
    chmodSync(join(folder, "runner_token_runner"), 0o640);
    writeFileSync(join(folder, "runner_token_runner"), RUNNER_TOKEN);
    const differ = await makeSecrets(folder, TOKEN_ARGS);
    expect(differ.exitCode).not.toBe(0);
    expect(differ.stderr).toContain("differ");
    chmodSync(join(folder, "runner_token_hub"), 0o640);
    writeFileSync(join(folder, "runner_token_hub"), "short");
    writeFileSync(join(folder, "runner_token_runner"), "short");
    const bad = await makeSecrets(folder, TOKEN_ARGS);
    expect(bad.exitCode).not.toBe(0);
    expect(bad.stderr).toContain("32 bytes");
  });

  test("SEC-004 a symbolic link at a token file is refused", async () => {
    const folder = newSecretsPath();
    mkdirSync(folder, { mode: 0o700 });
    await Bun.write(join(folder, "target"), "x");
    Bun.spawnSync(["ln", "-s", join(folder, "target"), join(folder, "runner_token_runner")]);
    const result = await makeSecrets(folder, TOKEN_ARGS);
    expect(result.exitCode).not.toBe(0);
    expect(result.stderr).toContain("runner_token_runner");
  });
});

describe.skipIf(process.platform === "win32")("preflight runner token (K12)", () => {
  test("K12 a folder with the two files of one value passes", async () => {
    await withFolder(async (folder) => {
      withPair(folder);
      expect((await secrets(folder)).ok).toBe(true);
    });
  });

  test.each(["runner_token_hub", "runner_token_runner"])("K12 %s missing, empty, a link, of another mode or of another size is refused", async (name) => {
    await withFolder(async (folder) => {
      withPair(folder);
      rmSync(join(folder, name));
      expect((await secrets(folder)).message).toContain(`missing or empty secret file ${folder}/${name}`);
      write(folder, name, "");
      expect((await secrets(folder)).message).toContain("missing or empty");
      write(folder, name, RUNNER_TOKEN, 0o444);
      expect((await secrets(folder)).message).toContain("mode 0440");
      write(folder, name, `${RUNNER_TOKEN}\n`);
      expect((await secrets(folder)).message).toContain("44 bytes");
      write(folder, name, "A".repeat(10));
      expect((await secrets(folder)).message).toContain("44 bytes");
    });
  });

  test("K12 two token files with different values are refused", async () => {
    await withFolder(async (folder) => {
      withPair(folder);
      write(folder, "runner_token_runner", `${"B".repeat(43)}=`);
      const result = await secrets(folder);
      expect(result.ok).toBe(false);
      expect(result.message).toContain("differ");
    });
  });

  test("K12 a token file of another owner or group is refused: the group of the runner file is the fifth argument", async () => {
    await withFolder(async (folder) => {
      withPair(folder);
      const wrongGroup = Number(process.getgid?.()) + 1;
      const result = await preflight("secrets", folder, OWNER, GROUP, String(wrongGroup));
      expect(result.ok).toBe(false);
      expect(result.message).toContain("runner_token_runner");
      const owner = await preflight("secrets", folder, String(Number(OWNER) + 1), GROUP, GROUP);
      expect(owner.ok).toBe(false);
    });
  });
});
