// The folder of the token of the zone of the routes (task H22): make-secrets makes it root:10001
// 0750 and resets the token, and preflight refuses a wrong owner, mode, an empty token or a
// symbolic link, and prints no value of the token.
import { afterEach, describe, expect, test } from "bun:test";
import { chmodSync, mkdirSync, rmSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { makeSecrets, newSecretsPath, removeScratchFolders } from "./make-secrets.ts";
import { secrets, withFolder, withPair } from "./preflight-fixture.ts";

afterEach(removeScratchFolders);

const TOKEN_VALUE = "made-up-token-of-the-zone";

function mode(path: string): number {
  return statSync(path).mode & 0o777;
}

/** The routes folder with the token, as make-secrets leaves them. */
function withToken(folder: string, content = TOKEN_VALUE, fileMode = 0o440): void {
  const routes = join(folder, "routes");
  mkdirSync(routes, { recursive: true });
  chmodSync(routes, 0o750);
  rmSync(join(routes, "cloudflare_token"), { force: true });
  writeFileSync(join(routes, "cloudflare_token"), content);
  chmodSync(join(routes, "cloudflare_token"), fileMode);
}

describe.skipIf(process.platform === "win32")("make-secrets folder of the token of the routes (task H22)", () => {
  test("makes the folder 0750 and resets the mode of a token there to 0440", async () => {
    const folder = newSecretsPath();
    expect((await makeSecrets(folder)).exitCode).toBe(0);
    expect(mode(join(folder, "routes"))).toBe(0o750);

    writeFileSync(join(folder, "routes", "cloudflare_token"), TOKEN_VALUE);
    chmodSync(join(folder, "routes", "cloudflare_token"), 0o644);
    const again = await makeSecrets(folder);
    expect(again.exitCode).toBe(0);
    expect(mode(join(folder, "routes", "cloudflare_token"))).toBe(0o440);
    expect(again.output).not.toContain(TOKEN_VALUE);
  });

  test("refuses a token that is a symbolic link", async () => {
    const folder = newSecretsPath();
    expect((await makeSecrets(folder)).exitCode).toBe(0);
    symlinkSync("/etc/hostname", join(folder, "routes", "cloudflare_token"));
    const result = await makeSecrets(folder);
    expect(result.exitCode).not.toBe(0);
    expect(result.output).toContain("symbolic link");
  });
});

describe.skipIf(process.platform === "win32")("preflight token of the routes (task H22)", () => {
  test("passes with no folder and with the folder and its token as make-secrets leaves them", async () => {
    await withFolder(async (folder) => {
      withPair(folder);
      expect(await secrets(folder)).toEqual({ ok: true, message: "" });
      withToken(folder);
      expect(await secrets(folder)).toEqual({ ok: true, message: "" });
    });
  });

  test.each([0o644, 0o400, 0o600])("refuses a token with mode %o and prints no value", async (fileMode) => {
    await withFolder(async (folder) => {
      withPair(folder);
      withToken(folder, TOKEN_VALUE, fileMode);
      const result = await secrets(folder);
      expect(result.ok).toBe(false);
      expect(result.message).toContain("cloudflare_token");
      expect(result.message).toContain("mode 0440");
      expect(result.message).not.toContain(TOKEN_VALUE);
    });
  });

  test("refuses an empty token, a folder that is not 0750 and a token that is a link", async () => {
    await withFolder(async (folder) => {
      withPair(folder);
      withToken(folder, "");
      expect((await secrets(folder)).message).toContain("is empty");

      withToken(folder);
      chmodSync(join(folder, "routes"), 0o755);
      expect((await secrets(folder)).message).toContain("mode 0750");

      chmodSync(join(folder, "routes"), 0o750);
      const link = join(folder, "routes", "cloudflare_token");
      writeFileSync(join(folder, "elsewhere"), TOKEN_VALUE);
      chmodSync(join(folder, "elsewhere"), 0o440);
      // Replace the token with a link to a file outside the folder.
      rmSync(link);
      symlinkSync(join(folder, "elsewhere"), link);
      const result = await secrets(folder);
      expect(result.ok).toBe(false);
      expect(result.message).toContain("symbolic link");
      expect(result.message).not.toContain(TOKEN_VALUE);
    });
  });

  test("warns of another file in the folder that the hub reads", async () => {
    await withFolder(async (folder) => {
      withPair(folder);
      withToken(folder);
      writeFileSync(join(folder, "routes", "cloudflare_token.bak"), TOKEN_VALUE);
      const result = await secrets(folder);
      expect(result.ok).toBe(true);
      expect(result.message).toContain("cloudflare_token.bak");
      expect(result.message).not.toContain(TOKEN_VALUE);
    });
  });
});
