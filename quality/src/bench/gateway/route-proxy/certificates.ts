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

/** Each of `names` with a certificate of its own. */
export const certify = (names: string[]): Certified[] => names.map(certifyOne);

export const certifyOne = (name: string): Certified => ({ name, ...selfSigned(name) });

/** All `names` with the one certificate of `wildcard`: quick to make for a long table where the certificates do not matter. */
export function certifyTogether(names: string[], wildcard: string): Certified[] {
  const shared = selfSigned(wildcard);
  return names.map((name) => ({ name, ...shared }));
}

function selfSigned(name: string): Omit<Certified, "name"> {
  const folder = mkdtempSync(join(tmpdir(), "anima-bench-certificates-"));
  const [key, chain] = [join(folder, "key.pem"), join(folder, "chain.pem")];
  try {
    const made = Bun.spawnSync([
      "openssl", "req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1", "-nodes", "-days", "2",
      "-subj", `/CN=${name}`, "-addext", `subjectAltName=DNS:${name}`, "-keyout", key, "-out", chain,
    ]);
    if (!made.success) throw new BenchError(`openssl: ${made.stderr.toString().trim()}`);
    return { chain: readFileSync(chain, "utf8"), key: readFileSync(key, "utf8") };
  } finally {
    rmSync(folder, { recursive: true });
  }
}
