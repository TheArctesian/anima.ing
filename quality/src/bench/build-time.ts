// The sub-command `g5-build`: wall time of a clean release build of the shipped binaries, with no compiler cache.
import { rmSync } from "node:fs";
import { join } from "node:path";
import { numberOf, valueOf } from "./arguments.ts";
import { record } from "./run-record.ts";
import { commitOf } from "./count/tree.ts";

const PACKAGES = ["-p", "anima-hub", "-p", "anima-cli", "-p", "anima-daemon"];

export function buildTime(root: string, args: string[]): number {
  const tree = valueOf(args, "--tree") ?? root;
  const commit = commitOf(tree, "HEAD");
  const target = join(tree, "target-clean");
  for (let run = 0; run < numberOf(args, "--runs", 1); run++) {
    rmSync(target, { recursive: true, force: true });
    const started = performance.now();
    const built = Bun.spawnSync(["cargo", "build", "--release", "--locked", ...PACKAGES], {
      cwd: tree, env: { ...process.env, CARGO_TARGET_DIR: target, RUSTC_WRAPPER: "", CARGO_INCREMENTAL: "0" },
      stdout: "ignore", stderr: "inherit",
    });
    const seconds = (performance.now() - started) / 1000;
    rmSync(target, { recursive: true, force: true });
    if (built.exitCode !== 0) throw new Error(`bench: clean build failed with exit ${built.exitCode}`);
    const path = record({
      metric: "G5-build", commit, unit: "s", samples: [seconds],
      clock: { start: "cargo build spawned on an empty target dir", stop: "cargo exits", where: `${tree} (no sccache)` },
      notes: ["unpinned: a build uses each core; run under with-timed-lock so no other build of the run competes"],
    });
    console.log(`bench: clean release build ${seconds.toFixed(1)} s; ${path}`);
  }
  return 0;
}
