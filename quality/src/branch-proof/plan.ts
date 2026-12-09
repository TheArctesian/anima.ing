import { inputs } from "./inputs.ts";
import { reuse, type BranchProof } from "./proof.ts";
import { priorRuns } from "./runs.ts";

const env = process.env;
const branch = env["GITHUB_SHA"] ?? "";
const dev = env["DEV_SHA"] ?? "";
const tree = process.argv[2] ?? "";
const crates = env["RUST_CRATES"];
const rust = env["RUST_NEEDED"] === "true" ? (crates ? `crates:${crates}` : "workspace") : "none";
const proof: BranchProof = {
  branch, dev, tree, fingerprint: inputs(process.cwd(), tree),
  coverage: {
    "rust-lint": rust, "rust-test": rust,
    go: env["GO_NEEDED"] === "true" ? "module" : "none",
    bun: env["DOCUMENTS_ONLY"] === "true" ? "none" : "workspace",
    quality: "repository",
    macos: env["MACOS_NEEDED"] === "true" ? "native" : "none",
  },
};
const sources = reuse(process.cwd(), env["BEFORE"] ?? "", proof, () =>
  priorRuns(env["GITHUB_REPOSITORY"] ?? "", env["GITHUB_REPOSITORY_ID"] ?? "", env["GITHUB_REF_NAME"] ?? ""),
);
console.log(`plan=${JSON.stringify({ version: 1, ...proof, sources })}`);
