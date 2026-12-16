// The route proxy of task H21 in the deploy (R-747, SF-329, GW-002, DB-001).
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { compose, networksOf, ROOT, service } from "./compose-file.ts";

const proxy = service("proxy");
const hub = service("hub");
const dockerfile = readFileSync(join(ROOT, "deploy", "route-proxy", "Dockerfile"), "utf8");
const hubDockerfile = readFileSync(join(ROOT, "deploy", "hub", "Dockerfile"), "utf8");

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

  test("SEC-001 it adds no capability and publishes no port", () => {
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
