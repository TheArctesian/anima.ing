// Reads the text files of a commit from git, so that a count needs no checkout.

export interface TreeFile {
  path: string;
  text: string;
}

function git(root: string, args: string[], stdin?: string): Buffer {
  const run = Bun.spawnSync(["git", ...args], { cwd: root, stdin: stdin === undefined ? "ignore" : Buffer.from(stdin) });
  if (run.exitCode !== 0) throw new Error(`git ${args.join(" ")} failed: ${run.stderr.toString()}`);
  return run.stdout;
}

export function commitOf(root: string, ref: string): string {
  return git(root, ["rev-parse", "--verify", `${ref}^{commit}`]).toString().trim();
}

/** Each blob of the commit that the filter keeps and that is text (no NUL byte). */
export function readTree(root: string, commit: string, keep: (path: string) => boolean): TreeFile[] {
  const entries = git(root, ["ls-tree", "-r", "-z", commit]).toString().split("\0").filter((line) => line !== "");
  const blobs = entries
    .map((line) => {
      const [meta = "", path = ""] = line.split("\t");
      const [mode, type, sha] = meta.split(" ");
      return { mode, type, sha, path };
    })
    .filter((entry) => entry.type === "blob" && entry.mode !== "120000" && keep(entry.path));
  const out = git(root, ["cat-file", "--batch"], blobs.map((blob) => blob.sha).join("\n") + "\n");
  const files: TreeFile[] = [];
  let at = 0;
  for (const blob of blobs) {
    const headerEnd = out.indexOf(10, at);
    const size = Number(out.subarray(at, headerEnd).toString().split(" ")[2]);
    const body = out.subarray(headerEnd + 1, headerEnd + 1 + size);
    at = headerEnd + 1 + size + 1;
    if (!body.subarray(0, 8000).includes(0)) files.push({ path: blob.path, text: body.toString("utf8") });
  }
  return files;
}
