// The runner of the hub in the deploy (K12, task TH214, R-NEW-codev6j, OD-THR159 B).
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const ROOT = join(import.meta.dir, "..", "..");

type Secret = string | { source: string; target?: string };
interface Container {
  profiles?: string[];
  image?: string;
  user?: string;
  read_only?: boolean;
  cap_drop?: string[];
  cap_add?: string[];
  security_opt?: string[];
  ports?: unknown[];
  expose?: unknown[];
  volumes?: unknown[];
  tmpfs?: string[];
  secrets?: Secret[];
  environment?: Record<string, string>;
  networks?: Record<string, { ipv4_address?: string } | null> | string[];
  init?: boolean;
  ulimits?: Record<string, unknown>;
  pids_limit?: string;
  cpus?: string;
  mem_limit?: string;
  memswap_limit?: string;
  depends_on?: Record<string, { condition: string }>;
  restart?: string;
  stop_grace_period?: string;
}
interface Compose {
  services: Record<string, Container>;
  networks: Record<string, { internal?: boolean; enable_ipv6?: boolean; ipam?: { config?: { subnet?: string }[] } }>;
  volumes: Record<string, unknown>;
  secrets: Record<string, { file: string }>;
}

const compose = Bun.YAML.parse(readFileSync(join(ROOT, "deploy", "compose.yaml"), "utf8")) as Compose;
const runner = compose.services["runner"] as Container;
const hub = compose.services["hub"] as Container;
const dockerfile = readFileSync(join(ROOT, "deploy", "runner", "Dockerfile"), "utf8");
const hubDockerfile = readFileSync(join(ROOT, "deploy", "hub", "Dockerfile"), "utf8");

function networksOf(service: Container): string[] {
  return Array.isArray(service.networks) ? service.networks : Object.keys(service.networks ?? {});
}

function secretSources(service: Container): string[] {
  return (service.secrets ?? []).map((secret) => (typeof secret === "string" ? secret : secret.source));
}

describe("runner service starts with each deployment (OD-THR159 B)", () => {
  test("OD-THR159 it has no profile, so a plain docker compose up -d starts it, and the hub has a default socket for it", () => {
    expect(runner).toBeDefined();
    expect(runner.profiles).toBeUndefined();
    expect(hub.environment?.["ANIMA_RUNNER_SOCKET"]).toBe("${ANIMA_RUNNER_SOCKET:-/run/anima-runner/runner.sock}");
    expect(hub.environment?.["ANIMA_RUNNER_UID"]).toBe("10003");
    expect(hub.environment?.["ANIMA_RUNNER_TOKEN_FILE"]).toBe("/run/secrets/runner_token");
    expect(runner.restart).toBe("unless-stopped");
  });

  test("SEC-001 K12 it keeps a read-only root, no new privileges and exactly SETUID, SETGID and KILL", () => {
    expect(runner.read_only).toBe(true);
    expect(runner.cap_drop).toEqual(["ALL"]);
    expect(runner.cap_add).toEqual(["SETUID", "SETGID", "KILL"]);
    expect(runner.security_opt).toContain("no-new-privileges:true");
    expect(runner.user).toBe("0:0");
    expect(runner.init).toBe(true);
    expect(runner.ulimits).toEqual({ core: 0 });
  });

  test("K12 Section 9 it has limits of its own, with no swap, and a stop time that holds the clean-up of the runs", () => {
    expect(runner.pids_limit).toBe("${ANIMA_RUNNER_PIDS:-1024}");
    expect(runner.cpus).toBe("${ANIMA_RUNNER_CPUS:-1.0}");
    expect(runner.mem_limit).toBe("${ANIMA_RUNNER_MEMORY:-2g}");
    expect(runner.memswap_limit).toBe(runner.mem_limit);
    expect(runner.stop_grace_period).toBe("30s");
    expect(runner.environment?.["ANIMA_RUNNER_SLOTS"]).toBe("${ANIMA_RUNNER_SLOTS:-2}");
    expect(runner.environment?.["ANIMA_RUNNER_RUN_DISK"]).toBe("${ANIMA_RUNNER_RUN_DISK:-4g}");
  });

  test("K12 Section 2.3 its memory file systems are /tmp and /runs, with the size and the mode of the contract", () => {
    expect(runner.tmpfs).toEqual([
      "/tmp:rw,nosuid,nodev,size=256m,mode=1777",
      "/runs:rw,nosuid,nodev,size=${ANIMA_RUNNER_HOMES:-256m},mode=1733",
    ]);
  });
});

describe("what the runner never holds (K12 Section 3, SEC-004, DB-001)", () => {
  test("SEC-004 its only secret is runner_token_runner, read as runner_token, and the hub's is runner_token_hub", () => {
    expect(runner.secrets).toEqual([{ source: "runner_token_runner", target: "runner_token" }]);
    expect(hub.secrets).toContainEqual({ source: "runner_token_hub", target: "runner_token" });
    for (const [name, service] of Object.entries(compose.services)) {
      if (name !== "runner") expect(secretSources(service)).not.toContain("runner_token_runner");
      if (name !== "hub") expect(secretSources(service)).not.toContain("runner_token_hub");
    }
  });

  test("K12 it has no key, database, R2, updater, certificate, broker, tailscale or Docker path, and no host path at all", () => {
    expect(runner.volumes).toEqual(["runner_data:/var/lib/anima-runner", "runner_socket:/run/anima-runner:ro"]);
    const text = JSON.stringify(runner);
    for (const word of ["anima_key", "ANIMA_KEY_FILE", "DATABASE", "database_url", "r2_", "updater", "certs", "anima-broker", "tailscale", "docker.sock", "cloudflare"]) {
      expect(text).not.toContain(word);
    }
    for (const entry of runner.volumes ?? []) expect(typeof entry).toBe("string");
  });

  test("LOG-007 no environment value of the runner holds a secret: the token comes from a file", () => {
    for (const [key, value] of Object.entries(runner.environment ?? {})) {
      if (/(PASSWORD|TOKEN|SECRET|KEY)/.test(key)) expect(key).toMatch(/_FILE$/);
      expect(`${key}=${value}`).not.toMatch(/:\/\/[^/\s:@]+:[^/\s@]+@/);
    }
  });

  test("K12 it publishes no port and exposes none", () => {
    expect(runner.ports).toBeUndefined();
    expect(runner.expose).toBeUndefined();
  });
});

describe("network isolation (K12 Section 2.3, DB-001, GW-002)", () => {
  test("DB-001 it joins only the network runner, at a fixed address, and no other service joins it", () => {
    expect(networksOf(runner)).toEqual(["runner"]);
    expect((runner.networks as Record<string, { ipv4_address?: string }>)["runner"]?.ipv4_address).toBe("${ANIMA_RUNNER_IP:-172.30.6.10}");
    const members = Object.entries(compose.services)
      .filter(([, service]) => networksOf(service).includes("runner"))
      .map(([name]) => name);
    expect(members).toEqual(["runner"]);
    expect(networksOf(hub)).not.toContain("runner");
  });

  test("K12 the network runner has a route out, no IPv6 and the subnet 172.30.6.0/24 that the firewall holds", () => {
    const network = compose.networks["runner"];
    expect(network?.internal).not.toBe(true);
    expect(network?.enable_ipv6).toBe(false);
    expect(network?.ipam?.config).toEqual([{ subnet: "${ANIMA_RUNNER_SUBNET:-172.30.6.0/24}" }]);
  });

  test("K12 the deny list of the hub holds the subnet of the runner, so a check of a device cannot reach it", () => {
    expect((hub.environment?.["ANIMA_PROBE_DENY"] ?? "").split(",")).toContain("${ANIMA_RUNNER_SUBNET:-172.30.6.0/24}");
  });

  test("K12 it has no broker socket: the only channel is the volume runner_socket, read-only in the runner and read-write in the hub", () => {
    expect(runner.volumes).toContain("runner_socket:/run/anima-runner:ro");
    expect(hub.volumes).toContain("runner_socket:/run/anima-runner");
    expect(compose.volumes).toHaveProperty("runner_socket");
    expect(compose.volumes).toHaveProperty("runner_data");
    expect(runner.environment?.["ANIMA_RUNNER_HUB_SOCKET"]).toBe("/run/anima-runner/runner.sock");
  });

  test("K12 it starts after the hub, and the hub does not wait for it", () => {
    expect(runner.depends_on).toEqual({ hub: { condition: "service_started" } });
    expect(Object.keys(hub.depends_on ?? {})).not.toContain("runner");
  });
});

describe("runner image (K12 Section 2.1, BOT-031)", () => {
  test("it builds only anima-runner with one cargo line, and no test target or feature", () => {
    expect(dockerfile.split("\n").filter((line) => line.includes("cargo build"))).toEqual(["RUN cargo build --release --locked --bin anima-runner"]);
    for (const flag of ["--all-targets", "--tests", "--features", "--all-features", "test-support"]) expect(dockerfile).not.toContain(flag);
  });

  test("it uses the Rust version that rust-toolchain.toml pins, and the dated Debian slim tag of the hub image", () => {
    const pinned = /^channel = "(\d+\.\d+\.\d+)"$/m.exec(readFileSync(join(ROOT, "rust-toolchain.toml"), "utf8"))?.[1];
    expect(pinned).toBeDefined();
    expect(dockerfile).toContain(`FROM rust:${pinned}-bookworm AS build`);
    const debian = (text: string) => /^FROM (debian:bookworm-\d{8}-slim)$/m.exec(text)?.[1];
    expect(debian(dockerfile)).toBeDefined();
    expect(debian(dockerfile)).toBe(debian(hubDockerfile));
  });

  test("BOT-031 it installs exactly the packages of the contract and no vendor program or node", () => {
    const install = /apt-get install --no-install-recommends -y ([^\\&]*?)\s*\\?\s*&&/s.exec(dockerfile)?.[1] ?? "";
    expect(install.trim().split(/\s+/)).toEqual(["ca-certificates", "git", "bash", "curl", "tar", "gzip", "xz-utils", "coreutils"]);
    const code = dockerfile.split("\n").filter((line) => !line.trimStart().startsWith("#")).join("\n");
    for (const word of ["claude", "codex", "node", "npm", "npx", "bun", "pip", "@anthropic", "openai"]) {
      expect(code.toLowerCase()).not.toMatch(new RegExp(`\\b${word}\\b`));
    }
    expect(code.split("\n").filter((line) => line.startsWith("COPY --from=build"))).toEqual([
      "COPY --from=build /src/target/release/anima-runner /usr/local/bin/anima-runner",
    ]);
  });

  test("K12 Section 2.2 it makes the supervisor 10003, the install user 10004 and the run users 10100 to 10163, each with a group of its number, none with a shell", () => {
    expect(dockerfile).toContain("useradd --uid 10003 --gid 10003 --no-create-home --shell /usr/sbin/nologin anima-runner");
    expect(dockerfile).toContain("useradd --uid 10004 --gid 10004 --no-create-home --shell /usr/sbin/nologin anima-install");
    expect(dockerfile).toContain("seq 10100 10163");
    expect(dockerfile).toContain('groupadd --gid "$slot" "run$slot"');
    expect(dockerfile).toContain('useradd --uid "$slot" --gid "$slot" --no-create-home --shell /usr/sbin/nologin "run$slot"');
    expect(dockerfile).not.toMatch(/--shell \/bin\/(ba)?sh/);
    expect(dockerfile).toMatch(/^USER 0:0$/m);
    expect(dockerfile).toMatch(/^ENTRYPOINT \["anima-runner"\]$/m);
  });

  test("K12 Section 2.3 both images make the socket folder 10001:10003 2750, so the volume has that owner whichever comes first", () => {
    for (const file of [dockerfile, hubDockerfile]) {
      const runtime = file.slice(file.lastIndexOf("\nFROM debian"));
      expect(runtime).toContain("install -d -o 10001 -g 10003 -m 0750 /run/anima-runner");
      expect(runtime).toContain("chmod 2750 /run/anima-runner");
    }
    expect(hubDockerfile).toMatch(/^USER 10001:10001$/m);
  });

  test("K12 Section 6 the volume has programs/ for the install user and work/ with the sticky mode 1733", () => {
    expect(dockerfile).toContain("install -d -o 10004 -g 10004 -m 0755 /var/lib/anima-runner/programs");
    expect(dockerfile).toContain("install -d -o 10003 -g 10003 -m 1733 /var/lib/anima-runner/work");
  });

  test("SEC-005 every workspace member is in its build context, so cargo can load the workspace", () => {
    const manifest = Bun.TOML.parse(readFileSync(join(ROOT, "Cargo.toml"), "utf8")) as { workspace?: { members?: string[] } };
    for (const member of manifest.workspace?.members ?? []) {
      const top = member.startsWith("crates/") ? "crates" : member;
      expect(dockerfile).toContain(top === "crates" ? "COPY crates ./crates" : `COPY ${member} ./${member}`);
    }
  });

  test("the build context allows the workspace and nothing else, as for the route proxy", () => {
    const allowed = readFileSync(join(ROOT, "deploy", "runner", "Dockerfile.dockerignore"), "utf8");
    expect(allowed).toContain("\n*\n");
    expect(allowed).toContain("!Cargo.lock");
    expect(allowed).not.toContain("secrets");
  });
});

describe("install and upgrade path (K12 Section 2.4, VPS-005)", () => {
  const readme = readFileSync(join(ROOT, "deploy", "README.md"), "utf8");

  test("K12 the README applies the firewall rule before the start, and makes the live VPS step wait for the operator", () => {
    const first = readme.slice(readme.indexOf("## First start"), readme.indexOf("## Order of start"));
    expect(first.indexOf("sudo sh bin/runner-firewall apply")).toBeGreaterThan(0);
    expect(first.indexOf("sudo sh bin/runner-firewall apply")).toBeLessThan(first.indexOf("docker compose up -d"));
    expect(readme).toContain("### The live VPS step (needs the confirmation of the operator, VPS-005)");
    expect(readme).toContain("**Not done by task TH214. No session changes the VPS before the operator confirms it in chat.**");
  });

  test("K12 preflight reads the runner firewall and the token files, and checks the subnet like the other networks", () => {
    const script = readFileSync(join(ROOT, "deploy", "bin", "preflight"), "utf8");
    expect(script).toContain("firewall) check_runner_firewall");
    expect(script).toContain('"ANIMA_RUNNER_SUBNET=${ANIMA_RUNNER_SUBNET:-172.30.6.0/24}"');
    expect(script).toContain("check_runner_token");
  });
});
