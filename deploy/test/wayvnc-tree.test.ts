import { expect, test } from "bun:test";
import { join } from "node:path";

const recipe = join(import.meta.dir, "../../apps/desktop/src-tauri/wayvnc-tree");

test.skipIf(process.platform !== "linux")("LVS-018: source pins and relocated runtime closure are enforced", () => {
  const result = Bun.spawnSync(["python3", join(recipe, "test_runtime.py")], {
    stdout: "pipe",
    stderr: "pipe",
    env: { ...process.env, PYTHONDONTWRITEBYTECODE: "1" },
  });
  expect(result.exitCode, result.stderr.toString()).toBe(0);
  expect(result.stderr.toString()).toContain("Ran 2 tests");
  expect(result.stderr.toString()).not.toContain("skipped");
});
