import { spawnSync } from "node:child_process";

function git(root: string, args: string[], input?: string): string | undefined {
  const done = spawnSync("git", args, { cwd: root, encoding: "utf8", input });
  return done.status === 0 ? done.stdout : undefined;
}

/** Compares with HEAD, not the worktree: a merge that is not committed is not in it. */
function layoutsThatDiffer(root: string, screen: string, commit: string): string[] | undefined {
  const changed = git(root, ["diff", "--name-only", `${commit}..HEAD`, "--", `:(literal)${screen}`]);
  return changed?.split("\n").filter((path) => path.endsWith(".svelte") || path.endsWith(".css"));
}

/** The comparisons that no other comparison contains: one on a branch with no merge, one of each side after a merge. */
function latest(root: string, commits: readonly string[]): string[] {
  const known = (git(root, ["cat-file", "--batch-check=%(objecttype) %(objectname)"], commits.map((commit) => `${commit}^{commit}\n`).join("")) ?? "")
    .split("\n")
    .flatMap((line) => /^commit ([0-9a-f]+)$/.exec(line)?.[1] ?? []);
  if (known.length === 0) return [];
  return (git(root, ["merge-base", "--independent", ...new Set(known)]) ?? "").split("\n").filter((commit) => commit !== "");
}

/**
 * How many layout files of the screen no comparison saw as they are now; the last of `compared` is the one that the record names.
 * A file that both sides of a merge changed is as neither side compared it, so it counts.
 */
export function layoutChangedSince(root: string, screen: string, compared: readonly string[]): number | undefined {
  const named = compared.at(-1);
  if (named === undefined) return undefined;
  const changed = layoutsThatDiffer(root, screen, named);
  if (changed === undefined || changed.length === 0 || compared.length === 1) return changed?.length;
  return latest(root, compared)
    .map((commit) => new Set(layoutsThatDiffer(root, screen, commit)))
    .reduce((left, differs) => left.filter((path) => differs.has(path)), changed).length;
}
