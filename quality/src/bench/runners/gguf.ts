// Uses RustingStrata by Vasyl Trefilov. Pilot only, with a single known MTP head.
import { createHash } from "node:crypto";
import { lstat, readdir } from "node:fs/promises";
import { basename, dirname, join } from "node:path";
import { digest, localFolder } from "./artifacts/files.ts";
import type { Launch, Options } from "./options.ts";

const ARTIFACT = "55983c5a75a1ab969824077b3bb3de4146e82a9234072b48ad4e8f92ad3fe9f1";
const STRATA = "e540a2008f7f70496245c954280025b7ac8ce5f8806ccba5667960206cf91b35";
const NVRTC = "43731e24cd89e3749826304f304e8aa11fbecf1188715271b1f5018d6212b5e6";
const BUILTINS = "eccaa824230ee7858a94a3055cb01f1cb634df05d313880d0bdcf195161fcb4e";
const LLAMA = "3573b2df27172c4e2d4b4261274b85772aef47f535df42fdb8ad07e8eb0d3239";
const modelId = "qwen3.6-35b-a3b";

async function verify(path: string, size: number, expected: string, signal?: AbortSignal) {
  if (await digest(path, size, signal) !== expected) throw new Error("Pilot input digest mismatch");
}

// Same normalized flat bundle as model/install/bundle.rs, including CUDA libraries.
async function llama(path: string, signal?: AbortSignal) {
  const folder = dirname(path);
  localFolder(folder);
  const files = (await readdir(folder)).sort();
  if (basename(path) !== "llama-server" || files.length > 256) throw new Error("Expected b13146 CUDA bundle");
  let left = 1_199_404_534;
  const bundle = createHash("sha256");
  for (const name of files) {
    const file = join(folder, name);
    const { size } = await lstat(file);
    left -= size;
    if (left < 0) throw new Error("Extra bundle content");
    bundle.update(name + "\0").update(Buffer.from(await digest(file, size, signal), "hex"));
  }
  if (left !== 0 || bundle.digest("hex") !== LLAMA) throw new Error("Unrecognized llama.cpp bundle");
}

export async function gguf(input: Options & { signal?: AbortSignal }, port: number, key: string, margin: number): Promise<Launch> {
  const { executable, nvrtc, model } = input;
  const shared = { authenticated: true, artifact: ARTIFACT, modelId };
  await verify(model, 22_853_663_008, ARTIFACT, input.signal);
  const load = ["--model", model, "--alias", modelId, "--threads", "12"];
  if (input.engine === "llama.cpp") {
    await llama(executable, input.signal);
    const command = [executable, ...load, "--host", "127.0.0.1", "--port", String(port), "--ctx-size", "4096",
      "--parallel", "1", "--fit", "on", "--fit-target", String(margin), "--no-webui", "--no-cache-prompt", "--cache-ram", "0"];
    return { ...shared, command, release: "b13146", env: { LLAMA_API_KEY: key, LD_LIBRARY_PATH: dirname(executable) } };
  }
  if (input.engine !== "rustingstrata") throw new Error("Expected a GGUF engine");
  await verify(executable, 34_553_352, STRATA, input.signal);
  await verify(nvrtc, 104_487_248, NVRTC, input.signal);
  const builtins = join(dirname(nvrtc), "libnvrtc-builtins.so.12.8");
  await verify(builtins, 6_338_504, BUILTINS, input.signal);
  const command = [executable, "serve", ...load, "--addr", "127.0.0.1:" + String(port), "--gpu", "--ctx", "4096",
    "--no-webui", "--arena", "--chunk", "1024", "--mtp", String(input.drafts), "--cache-ram", "0",
    "--vram-margin", String(margin), "--max-ram", String(input.hostMiB - 2048)];
  return { ...shared, command, release: "1.8.5", env: { STRATA_API_KEY: key, STRATA_NVRTC: nvrtc } };
}
