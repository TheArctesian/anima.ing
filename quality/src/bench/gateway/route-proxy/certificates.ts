// Certificates of the harness, each with its own P-256 key and signed by itself, as `src/tests/tls.rs` of the proxy makes them.
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { BenchError } from "../../hub/runs.ts";

export interface Certified {
  name: string;
  chain: string;
  key: string;
}

export function certify(names: string[]): Certified[] {
  const folder = mkdtempSync(join(tmpdir(), "anima-bench-certificates-"));
  const [key, chain] = [join(folder, "key.pem"), join(folder, "chain.pem")];
  try {
    return names.map((name) => {
      const made = Bun.spawnSync([
        "openssl", "req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1", "-nodes", "-days", "2",
        "-subj", `/CN=${name}`, "-addext", `subjectAltName=DNS:${name}`, "-keyout", key, "-out", chain,
      ]);
      if (!made.success) throw new BenchError(`openssl: ${made.stderr.toString().trim()}`);
      return { name, chain: readFileSync(chain, "utf8"), key: readFileSync(key, "utf8") };
    });
  } finally {
    rmSync(folder, { recursive: true });
  }
}
