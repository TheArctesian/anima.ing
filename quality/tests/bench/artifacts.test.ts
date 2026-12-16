import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { chmodSync, existsSync, lstatSync, mkdtempSync, mkdirSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { specialty } from "../../src/bench/runners/artifacts.ts";
import { exlDigest, exlFiles, exlRevision, ninferDigest, ninferRevision } from "../../src/bench/runners/artifacts/checkpoints.ts";
import { headers, sitePackages } from "../../src/bench/runners/artifacts/exl3.ts";
import { checkpoint, localFolder, packageTree, type Pin } from "../../src/bench/runners/artifacts/files.ts";
import { type Pilot } from "../../src/bench/runners/artifacts/input.ts";
import { argumentsFor, authentication } from "../../src/bench/runners/artifacts/ninfer.ts";

const example: Pilot = {
  engine: "ninfer", executable: "/opt/ninfer/ninfer-serve", model: "/models/qwen", port: 30421,
  key: "benchmark-credential", directory: "/private", host: false, drafts: 0,
};
const sha = (value: string) => createHash("sha256").update(value).digest("hex");
const pins: Pin[] = [["model", 4, sha("same")]];

async function temporary(check: (path: string) => Promise<void>) {
  const path = realpathSync(mkdtempSync(join(tmpdir(), "runner-test-")));
  try {
    await check(path);
  } finally {
    rmSync(path, { recursive: true, force: true });
  }
}

test("separate artifacts bind every shard to the research revision", () => {
  expect(ninferRevision).toEndWith("@f52a5a9984e29879c4af39b096325f93a1aff8d3");
  expect(exlRevision).toEndWith("@d63c90b9cf3c3d6a2eac7d61781a6082a0bfdc66");
  expect(ninferDigest).toBe("3e33297645dc33557751be1a3c407a74ed7c00f34909b5d4e8cfdce91b3dbe84");
  expect(exlDigest).toBe("69891a0c66b7844e4b89f63f50bafa9a4c5d178e2fba6a10ece40e4493899990");
  expect(exlFiles.filter(([file]) => file.endsWith(".safetensors"))).toHaveLength(3);
});

test("NInfer keeps credentials out of argv and fixes the listener and capped MTP recipe", () => {
  const plain = argumentsFor(example, "/private/ninfer.json");
  expect(plain).toContain("127.0.0.1");
  expect(plain).toContain("--no-webui");
  expect(plain).toContain("--no-prefix-reuse");
  expect(plain).toContain("none");
  expect(plain).not.toContain("--draft-tokens");
  expect(plain).not.toContain("--expert-residency");
  const mtp = argumentsFor({ ...example, drafts: 2 }, "/private/ninfer.json");
  expect(mtp.slice(-4)).toEqual(["--spec", "mtp", "--draft-tokens", "2"]);
  const capped = argumentsFor({ ...example, drafts: 2, host: true }, "/private/ninfer.json");
  expect(capped).toEqual([...mtp, "--expert-residency", "host", "--expert-cache-mib", "7168"]);
  expect(capped.join(" ")).not.toContain(example.key);
});

test("unsupported launch options are rejected before file access", async () => {
  await expect(specialty({ ...example, drafts: 1 })).rejects.toThrow("drafts");
  await expect(specialty({ ...example, engine: "exl3", host: true })).rejects.toThrow("device mode");
  await expect(specialty({ ...example, engine: "exl3", drafts: 2 })).rejects.toThrow("no drafts");
  await expect(specialty({ ...example, port: 0 })).rejects.toThrow("port");
  await expect(specialty({ ...example, key: "bad\nkey" })).rejects.toThrow("key");
});

test("missing, altered, linked and additional model files fail closed", () => temporary(async (dir) => {
  const file = join(dir, "model");
  await expect(checkpoint(dir, pins)).rejects.toThrow("Missing");
  writeFileSync(file, "same");
  writeFileSync(join(dir, "README.md"), "documentation");
  await checkpoint(dir, pins);
  await expect(checkpoint(dir, pins, AbortSignal.abort(new Error("Stopped")))).rejects.toThrow("Stopped");
  writeFileSync(file, "fake");
  await expect(checkpoint(dir, pins)).rejects.toThrow("digest");
  writeFileSync(file, "short");
  await expect(checkpoint(dir, pins)).rejects.toThrow("size");
  writeFileSync(file, "same");
  writeFileSync(join(dir, "extra.py"), "extra");
  await expect(checkpoint(dir, pins)).rejects.toThrow("Unexpected");
  rmSync(join(dir, "extra.py"));
  rmSync(file);
  symlinkSync("README.md", file);
  await expect(checkpoint(dir, pins)).rejects.toThrow("Unexpected");
}));

test("pin includes executable dependencies and rejects links in the tree", () => temporary(async (dir) => {
  mkdirSync(join(dir, "backend"));
  const lib = join(dir, "backend", "lib.so");
  const pin: Pin = ["runner", 4, sha("backend/lib.so\0" + "4\0" + sha("same") + "\n")];
  writeFileSync(lib, "same");
  await packageTree(dir, 1, pin);
  writeFileSync(lib, "fake");
  await expect(packageTree(dir, 1, pin)).rejects.toThrow("integrity");
  symlinkSync("backend", join(dir, "alias"));
  await expect(packageTree(dir, 1, pin)).rejects.toThrow("entry");
  expect(() => { localFolder(join(dir, "alias")); }).toThrow("without links");
}));

test("only a trusted interpreter and private scratch are accepted", () => temporary(async (dir) => {
  mkdirSync(join(dir, "bin"));
  const executable = join(dir, "bin", "python");
  writeFileSync(executable, "not Python");
  expect(() => sitePackages(executable)).toThrow("system Python");
  if (process.platform === "linux" && process.arch === "x64") {
    const input = { ...example, executable, directory: dir, model: dir };
    await expect(specialty(input)).rejects.toThrow("stock ninfer-serve");
    chmodSync(dir, 0o755);
    await expect(specialty(input)).rejects.toThrow("private scratch");
  }
}));

test.skipIf(process.platform !== "linux" || !existsSync("/usr/bin/cc"))(
  "EXL3 preflights the venv Python headers before model reads", () => temporary(async (dir) => {
    const executable = join(dir, "bin", "python");
    const include = join(dir, "include", "python3.12");
    mkdirSync(include, { recursive: true });
    const file = join(include, "Python.h");
    writeFileSync(file, "#define PY_VERSION_HEX 0x030b0000\n");
    expect(() => headers(executable)).toThrow("headers");
    writeFileSync(file, "#define PY_VERSION_HEX 0x030c0000\n");
    expect(headers(executable).C_INCLUDE_PATH.split(":")[0]).toBe(include);
  }),
);

test("NInfer config is private and refuses replacement", () => temporary(async (directory) => {
  const input = { ...example, directory };
  const path = authentication(input);
  expect(lstatSync(path).mode & 0o777).toBe(0o600);
  expect(await Bun.file(path).text()).toBe(JSON.stringify({ "api-key": input.key }));
  expect(() => authentication(input)).toThrow();
}));

// Run only the Python wire adapter. A socket pair supplies both ends
// without opening a port, importing CUDA or requiring model files.
const protocol = String.raw`
import json, runpy, socket, sys
from types import SimpleNamespace
adapter = runpy.run_path(sys.argv[1])
def prepare(prompt, limit):
    assert prompt.endswith("<|im_start|>assistant\n<think>\n\n</think>\n\n")
    assert limit == 2
    return adapter["events"]({"text":"good", "eos":True, "new_tokens":2,
        "cached_tokens":0, "eos_reason":"max_new_tokens"}, 10)

server = SimpleNamespace(credential=b"Bearer sample", prepare=prepare)
def exchange(method, path, body, authorized=True):
    auth = b"Authorization: Bearer sample\r\n" if authorized else b""
    payload = json.dumps(body).encode()
    client, peer = socket.socketpair()
    with client, peer:
        client.settimeout(1)
        client.sendall((method + " " + path + " HTTP/1.0\r\n").encode() + auth
            + b"Content-Length: " + str(len(payload)).encode() + b"\r\n\r\n" + payload)
        adapter["Chat"](peer, ("127.0.0.1", 0), server)
        peer.shutdown(socket.SHUT_WR)
        return client.makefile("rb").read()

assert b"401" in exchange("GET", "/v1/models", {}, False)
assert adapter["MODEL"].encode() in exchange("GET", "/v1/models", {})
body = {"model":adapter["MODEL"], "max_tokens":2, "messages":[{"role":"user","content":"test"}],
        "stream":True, "temperature":0, "stream_options":{"include_usage":True},
        "chat_template_kwargs":{"enable_thinking":False}}
route = "/v1/chat/completions"
assert b"401" in exchange("POST", route, body, False)
assert b"400" in exchange("POST", route, {**body,"tools":[]})
assert b"400" in exchange("POST", route, {**body,"max_tokens":4096})
reply = exchange("POST", route, body)
assert b'"content": "good"' in reply and b'"finish_reason": "length"' in reply
assert b'"total_tokens": 12' in reply and reply.endswith(b"data: [DONE]\n\n")
cancelled = []
engine = SimpleNamespace(enqueue=lambda job: None, num_remaining_jobs=lambda: 1,
    iterate=lambda: [{"text":"first"}], cancel=cancelled.append)
stream = adapter["generate"](engine, "probe", 10)
assert next(stream)
stream.close()
assert cancelled == ["probe"]
`;

test("EXL3 requires bearer auth, rejects tools, reports usage and cancels interrupted jobs", () => {
  const path = join(import.meta.dir, "../../src/bench/runners/artifacts/exl3.py");
  const check = Bun.spawnSync(["/usr/bin/python3", "-I", "-B", "-S", "-c", protocol, path], {
    env: {}, timeout: 5000,
  });
  expect(check.stderr.toString()).toBe("");
  expect(check.exitCode).toBe(0);
});
