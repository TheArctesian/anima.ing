// The route proxy of task H21 in the deploy (R-747, SF-329, GW-002, DB-001).
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const ROOT = join(import.meta.dir, "..", "..");

interface Container {
  profiles?: string[];
  image?: string;
  user?: string;
  read_only?: boolean;
  cap_drop?: string[];
  cap_add?: string[];
  security_opt?: string[];
  ports?: unknown[];
  volumes?: unknown[];
  environment?: Record<string, string>;
  networks?: Record<string, { ipv4_address?: string } | null> | string[];
}

interface Compose {
  services: Record<string, Container>;
  networks: Record<
    string,
    { internal?: boolean; ipam?: { config?: { subnet?: string }[] } }
  >;
}

const compose = Bun.YAML.parse(
  readFileSync(join(ROOT, "deploy", "compose.yaml"), "utf8"),
) as Compose;
const proxy = compose.services["proxy"] as Container;
const hub = compose.services["hub"] as Container;
const dockerfile = readFileSync(
  join(ROOT, "deploy", "route-proxy", "Dockerfile"),
  "utf8",
);
const hubDockerfile = readFileSync(
  join(ROOT, "deploy", "hub", "Dockerfile"),
  "utf8",
);

function networksOf(service: Container): string[] {
  return Array.isArray(service.networks)
    ? service.networks
    : Object.keys(service.networks ?? {});
}

describe("certificates of the routes (HOST-038, task H22)", () => {
  test("they are off by default and the token is a file, never a value", () => {
    const environment = hub.environment ?? {};
    expect(environment["ANIMA_ROUTES_CLOUDFLARE_TOKEN_FILE"]).toBe("${ANIMA_ROUTES_CLOUDFLARE_TOKEN_FILE:-}");
    expect(Object.keys(environment).filter((name) => /CLOUDFLARE.*TOKEN(?!_FILE)/.test(name))).toEqual([]);
    expect(environment["ANIMA_ROUTES_DNS_ZONE"]).toBe("${ANIMA_ROUTES_DNS_ZONE:-}");
  });
});

describe("route proxy service (R-747)", () => {

  test("it starts only under the profile routes, and the hub serves no socket by default", () => {
    expect(proxy.profiles).toEqual(["routes"]);
    expect(hub.environment?.["ANIMA_ROUTES_SOCKET"]).toBe(
      "${ANIMA_ROUTES_SOCKET:-}",
    );
    expect(proxy.environment?.["ANIMA_ROUTE_PROXY_LISTEN"]).toBe(
      "${ANIMA_ROUTE_PROXY_LISTEN:-}",
    );
  });

  test("SEC-001 it is hardened, adds no capability and publishes no port", () => {
    expect(proxy.read_only).toBe(true);
    expect(proxy.cap_drop).toEqual(["ALL"]);
    expect(proxy.security_opt).toContain("no-new-privileges:true");
    expect(proxy.cap_add).toBeUndefined();
    expect(proxy.ports).toBeUndefined();
  });

  test("GW-002 DB-001 it joins only its own network routes, at a fixed address, and no one else joins it", () => {
    expect(networksOf(proxy)).toEqual(["routes"]);
    expect(
      (proxy.networks as Record<string, { ipv4_address?: string }>)["routes"]
        ?.ipv4_address,
    ).toBe("${ANIMA_PROXY_IP:-172.30.5.10}");
    const members = Object.entries(compose.services)
      .filter(([, service]) => networksOf(service).includes("routes"))
      .map(([name]) => name);
    expect(members).toEqual(["proxy"]);
    expect(compose.networks["routes"]?.internal).not.toBe(true);
    expect(compose.networks["routes"]?.ipam?.config?.[0]?.subnet).toBe(
      "${ANIMA_ROUTES_SUBNET:-172.30.5.0/24}",
    );
  });

  test("SF-329 the user ID the hub answers is the user of the proxy image, and the socket folder is read-only in the proxy", () => {
    expect(hub.environment?.["ANIMA_ROUTES_PROXY_UID"]).toBe("10002");
    expect(dockerfile).toMatch(/^USER 10002:10001$/m);
    expect(proxy.user).toBeUndefined();
    expect(proxy.volumes).toEqual(["routes_socket:/run/anima-routes:ro"]);
  });

  test("both images make the socket folder 10001:10001 0750 in their runtime stage, so the volume has that owner whichever comes first", () => {
    for (const file of [dockerfile, hubDockerfile]) {
      const runtime = file.slice(file.lastIndexOf("\nFROM debian"));
      expect(runtime).toContain(
        "install -d -o 10001 -g 10001 -m 0750 /run/anima-routes",
      );
    }
  });

  test("the README makes the host firewall rule of the network routes a condition of the profile", () => {
    const readme = readFileSync(join(ROOT, "deploy", "README.md"), "utf8");
    expect(readme).toContain(
      "**Do not start the profile without a host firewall rule for the network `routes`.**",
    );
  });

  test("VP-13 preflight keeps the subnet of the network routes inside 172.30.0.0/16", () => {
    expect(
      readFileSync(join(ROOT, "deploy", "bin", "preflight"), "utf8"),
    ).toContain('"ANIMA_ROUTES_SUBNET=${ANIMA_ROUTES_SUBNET:-172.30.5.0/24}"');
  });
});

describe("route proxy image (SEC-005)", () => {
  test("it builds only the proxy binary with one cargo line, and no test target or feature", () => {
    const builds = dockerfile
      .split("\n")
      .filter((line) => line.includes("cargo build"));
    expect(builds).toEqual([
      "RUN cargo build --release --locked --bin anima-route-proxy",
    ]);
    for (const flag of [
      "--all-targets",
      "--tests",
      "--features",
      "--all-features",
      "test-support",
    ])
      expect(dockerfile).not.toContain(flag);
  });

  test("it uses the Rust version that rust-toolchain.toml pins, and a dated Debian slim tag", () => {
    const pinned = /^channel = "(\d+\.\d+\.\d+)"$/m.exec(
      readFileSync(join(ROOT, "rust-toolchain.toml"), "utf8"),
    )?.[1];
    expect(dockerfile).toContain(`FROM rust:${pinned}-bookworm AS build`);
    expect(dockerfile).toMatch(/^FROM debian:bookworm-\d{8}-slim$/m);
  });

  test("SEC-005 every workspace member is in its build context, so cargo can load the workspace", () => {
    const manifest = readFileSync(join(ROOT, "Cargo.toml"), "utf8");
    const members =
      (Bun.TOML.parse(manifest) as { workspace?: { members?: string[] } })
        .workspace?.members ?? [];
    for (const member of members) {
      const top = member.startsWith("crates/") ? "crates" : member;
      expect(dockerfile).toContain(
        top === "crates"
          ? "COPY crates ./crates"
          : `COPY ${member} ./${member}`,
      );
    }
  });
});
