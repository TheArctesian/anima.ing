// CPython 3.12 wheel from turboderp-org/exllamav3 v1.7.4
// f804b4d2b632488adb64bc15ae3eae0821c2e42afbbc48c2f270af872d4b3df5.
// The caller supplies a trusted venv, including Torch and its CUDA dependencies.
import { spawnSync } from "node:child_process";
import { lstatSync, readFileSync, realpathSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { exlDigest, exlFiles } from "./checkpoints.ts";
import { checkpoint, digest, localFolder, packageTree } from "./files.ts";
import type { Pilot } from "./input.ts";

const extension = "exllamav3_ext.cpython-312-x86_64-linux-gnu.so";

export function sitePackages(executable: string) {
  const bin = dirname(executable);
  const root = dirname(bin);
  localFolder(root);
  localFolder(bin);
  if (basename(bin) !== "bin" || !["python", "python3", "python3.12"].includes(basename(executable)) ||
      realpathSync(executable) !== "/usr/bin/python3.12") {
    throw new Error("Expected the system Python 3.12 linked from a trusted venv");
  }
  const config = join(root, "pyvenv.cfg");
  const entry = lstatSync(config);
  if (!entry.isFile() || entry.size > 8192) throw new Error("Invalid venv");
  const lines = readFileSync(config, "utf8").split("\n");
  if (!lines.includes("home = /usr/bin") || !lines.includes("include-system-site-packages = false")) {
    throw new Error("Expected a private system Python 3.12 venv");
  }
  const packages = join(root, "lib", "python3.12", "site-packages");
  localFolder(packages);
  return packages;
}

export async function wheel(executable: string, signal?: AbortSignal) {
  const site = sitePackages(executable);
  const hash = await digest(join(site, extension), 302_169_688, signal);
  if (hash !== "92b0acf5d4d3dacf0eb2d71116ba3c58c70b6ee25cd3cfbe2d327a5395a8986a") {
    throw new Error("EXL3 native extension digest mismatch");
  }
  await packageTree(join(site, "exllamav3"), 698,
    ["exllamav3", 14_726_346, "b6719cb6486e234724b1a38731ac376d7a23ab29a5959f9d4b2d24a7a2ab318b"], signal);
}

// Triton's NVIDIA driver compiles a Python extension on first generation.
export function headers(executable: string) {
  const include = join(dirname(dirname(executable)), "include");
  const paths = [join(include, "python3.12"), include, "/usr/include/python3.12"];
  if (paths.some((path) => path.includes(":"))) throw new Error("Invalid Python include path");
  const env = { C_INCLUDE_PATH: paths.join(":") };
  const test = spawnSync("/usr/bin/cc", ["-fsyntax-only", "-x", "c", "-"], {
    input: "#include <Python.h>\n#if PY_VERSION_HEX >> 16 != 0x030c\n#error version\n#endif\n",
    timeout: 5000, env: { ...env, PATH: "/usr/bin:/bin" },
  });
  if (test.status !== 0) throw new Error("Requires a C compiler and Python development headers");
  return env;
}

export async function exl3(input: Pilot) {
  await wheel(input.executable, input.signal);
  const compiler = headers(input.executable);
  await checkpoint(input.model, exlFiles, input.signal);
  const cache = join(input.directory, "pycache");
  const command = [input.executable, "-I", "-B", "-S", "-X", "pycache_prefix=" + cache,
    join(import.meta.dir, "exl3.py"), input.model, String(input.port)];
  const env = {
    ...compiler, ANIMA_BENCH_KEY: input.key, HF_HUB_OFFLINE: "1", TRANSFORMERS_OFFLINE: "1",
    TOKENIZERS_PARALLELISM: "false",
  };
  return { command, env, artifact: exlDigest, release: "1.7.4+cu128.torch2.10.0" };
}
