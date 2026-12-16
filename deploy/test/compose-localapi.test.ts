// deploy/compose.yaml LocalAPI proxy (D-4, VPN-005, NET-003, SEC-001).
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join, posix } from "node:path";
import { readConfig } from "../localapi/server.ts";
import { compose, networksOf, ROOT, service } from "./compose-file.ts";

const localapi = service("localapi");
const dockerfile = readFileSync(join(ROOT, "deploy", "localapi", "Dockerfile"), "utf8");
const defaults = readConfig({});
const TAILSCALE_MOUNT = { type: "bind", source: "/var/run/tailscale", target: "/run/tailscale", read_only: true };

describe("localapi service (D-4)", () => {
  test("SEC-001 localapi adds no capability and holds no secret", () => {
    expect(localapi.cap_add).toBeUndefined();
    expect(localapi.secrets).toBeUndefined();
  });

  test("D-4 localapi shares a network only with the hub, and that network is internal", () => {
    expect(networksOf(localapi)).toEqual(["localapi"]);
    expect(compose.networks["localapi"]?.internal).toBe(true);
    const members = Object.entries(compose.services).filter(([, s]) => networksOf(s).includes("localapi")).map(([name]) => name);
    expect(members.sort()).toEqual(["hub", "localapi"]);
  });

  test("D-4 the only mount is the tailscale socket directory, read-only", () => {
    expect(localapi.volumes).toEqual([TAILSCALE_MOUNT]);
  });

  test("D-4 the default socket path lies inside the mount", () => {
    expect(defaults.socketPath).toBe(posix.join(TAILSCALE_MOUNT.target, "tailscaled.sock"));
  });

  test("VPN-005 the hub reaches the proxy at localapi:<port the proxy listens on>, and does not wait for it", () => {
    const hub = service("hub");
    expect(hub.environment?.["ANIMA_TAILSCALE_LOCALAPI"]).toBe(`\${ANIMA_TAILSCALE_LOCALAPI:-localapi:${String(defaults.port)}}`);
    expect(Object.keys(hub.depends_on ?? {})).not.toContain("localapi");
    expect(networksOf(hub)).toContain("localapi");
  });

  test("NET-001 the probe deny list contains the localapi subnet", () => {
    const subnet = compose.networks["localapi"]?.ipam?.config?.[0]?.subnet;
    expect(subnet).toBe("${ANIMA_LOCALAPI_SUBNET:-172.30.2.0/24}");
    expect((compose.services["hub"]?.environment?.["ANIMA_PROBE_DENY"] ?? "").split(",")).toContain(subnet ?? "missing");
  });

  test("SEC-001 the image is pinned, runs as a numeric non-root user and installs nothing", () => {
    expect(dockerfile).toMatch(/^FROM oven\/bun:1\.\d+\.\d+-distroless$/m);
    expect(dockerfile).toMatch(/^USER (?!0(?::|$))\d+:\d+$/m);
    expect(dockerfile).not.toMatch(/^RUN /m);
    expect(dockerfile.split("\n").filter((line) => line.startsWith("COPY"))).toEqual(["COPY allow.ts server.ts ./"]);
    expect(localapi.build).toBe("./localapi");
  });

  test("D-4 the healthcheck needs no shell", () => {
    expect(localapi.healthcheck?.test[0]).toBe("CMD");
  });
});
