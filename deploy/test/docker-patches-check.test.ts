import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { check, excludedFromContext, ignoreRules } from "../bin/docker-patches-check";

const ROOT = join(import.meta.dir, "..", "..");
const MANIFEST = JSON.stringify({ patchedDependencies: { "@sveltejs/kit@2.70.3": "apps/client/patches/@sveltejs%2Fkit@2.70.3.patch" } });

const HEAD = `FROM oven/bun:1.3.14-slim AS web
WORKDIR /src
COPY package.json bun.lock ./
COPY apps/client/package.json ./apps/client/package.json
`;

describe("docker-patches-check", () => {
  test("the hub image of this commit copies each patch file before `bun install`", () => {
    const manifest = readFileSync(join(ROOT, "package.json"), "utf8");
    const dockerfile = readFileSync(join(ROOT, "deploy", "hub", "Dockerfile"), "utf8");
    const ignore = readFileSync(join(ROOT, "deploy", "hub", "Dockerfile.dockerignore"), "utf8");
    expect(manifest).toContain("patchedDependencies");
    expect(check(manifest, dockerfile, ignore)).toEqual([]);
  });

  test("fails when the patch directory comes after the install, as in the release 0.8.34", () => {
    const dockerfile = `${HEAD}RUN bun install --frozen-lockfile --filter @anima/client
COPY apps/client ./apps/client
`;
    const violations = check(MANIFEST, dockerfile, null);
    expect(violations).toHaveLength(1);
    expect(violations[0]?.signal).toBe("patch-not-copied");
    expect(violations[0]?.detail).toContain("copied only after the first `bun install`");
  });

  test("passes when the patch directory comes before the install", () => {
    const dockerfile = `${HEAD}COPY apps/client/patches ./apps/client/patches
RUN bun install --frozen-lockfile
COPY apps/client ./apps/client
`;
    expect(check(MANIFEST, dockerfile, null)).toEqual([]);
  });

  test("passes for one patch file copied to its own path, also with a line continuation", () => {
    const dockerfile = `${HEAD}COPY \\
  apps/client/patches/@sveltejs%2Fkit@2.70.3.patch \\
  ./apps/client/patches/@sveltejs%2Fkit@2.70.3.patch
RUN bun install
`;
    expect(check(MANIFEST, dockerfile, null)).toEqual([]);
  });

  test("fails when the patch lands at a different path in the image", () => {
    const dockerfile = `${HEAD}COPY apps/client/patches /tmp/patches
RUN bun install
`;
    expect(check(MANIFEST, dockerfile, null)).toHaveLength(1);
  });

});

describe("docker-patches-check: stages and the build context", () => {
  test("reads each stage on its own", () => {
    const dockerfile = `FROM scratch AS patches
COPY apps/client/patches ./apps/client/patches
FROM oven/bun AS web
COPY package.json ./
RUN bun install
FROM debian AS runtime
COPY --from=patches /apps/client/patches ./apps/client/patches
`;
    const violations = check(MANIFEST, dockerfile, null);
    expect(violations).toHaveLength(1);
    expect(violations[0]?.detail).toContain("stage web");
  });

  test("accepts a patch that an earlier stage copied and COPY --from puts at its path", () => {
    const dockerfile = `FROM scratch AS patches
COPY apps/client/patches ./apps/client/patches
FROM oven/bun AS web
COPY package.json ./
COPY --from=patches /apps/client/patches ./apps/client/patches
RUN bun install
`;
    expect(check(MANIFEST, dockerfile, null)).toEqual([]);
  });

  test("fails when the ignore file removes the patch file from the build context", () => {
    const dockerfile = `${HEAD}COPY apps/client/patches ./apps/client/patches
RUN bun install
`;
    const ignore = "*\n!package.json\n!apps/client/\n**/*.patch\n";
    const violations = check(MANIFEST, dockerfile, ignore);
    expect(violations.map((each) => each.signal)).toEqual(["patch-excluded"]);
    expect(excludedFromContext(ignoreRules("*\n!apps/client/\n"), "apps/client/patches/a.patch")).toBe(false);
  });

  test("passes when package.json names no patch", () => {
    expect(check("{}", `${HEAD}RUN bun install\n`, null)).toEqual([]);
  });
});
