import { createHash } from "node:crypto";

function git(root: string, ...args: string[]): string | undefined {
  const result = Bun.spawnSync(["git", ...args], { cwd: root, stderr: "pipe" });
  return result.exitCode === 0 ? result.stdout.toString() : undefined;
}

export function mockupRecord(path: string): boolean {
  return path === "docs/mockup/README.md" || /^docs\/mockup\/records\/[\w.-]+\.md$/.test(path);
}

function excluded(entry: string): boolean {
  if (!entry.startsWith("100644 blob ")) return false;
  const path = entry.slice(entry.indexOf("\t") + 1);
  return mockupRecord(path) || /^docs\/claims\/[\w.-]+\.md$/.test(path);
}

export function inputs(root: string, tree: string): string | undefined {
  const entries = git(root, "ls-tree", "-rz", "--full-tree", tree);
  if (entries === undefined) return undefined;
  return createHash("sha256").update(entries.split("\0").filter((entry) => !excluded(entry)).join("\0")).digest("hex");
}

export function mockupPush(root: string, before: string, head: string): boolean {
  if (!/^[0-9a-f]{40}$/.test(before) || git(root, "merge-base", "--is-ancestor", before, head) === undefined) return false;
  const diff = git(root, "diff", "--no-renames", "--diff-filter=AM", "--raw", "-z", before, head, "--");
  const paths = git(root, "diff", "--no-renames", "--name-only", "-z", before, head, "--");
  if (!diff || !paths) return false;
  const changes = diff.slice(0, -1).split("\0");
  return changes.length === 2 * (paths.split("\0").length - 1) && changes.every((entry, index) =>
    index % 2 === 0 ? /^:(000000|100644) 100644 /.test(entry) : mockupRecord(entry),
  );
}
