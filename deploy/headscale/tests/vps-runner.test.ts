import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { parseNftables, type Chain } from "../src/nftables.ts";
import { evaluateChain, resolvedChain, type Packet, type Verdict } from "./nft-eval.ts";

// TH214, K12 Section 2.4: the host firewall rule of the network of the runner.
const ruleset = parseNftables(readFileSync(join(import.meta.dir, "..", "vps", "nftables.conf"), "utf8"));
const chain = (name: string): Chain => resolvedChain(ruleset, "inet anima_filter", name);

const RUNNER = "172.30.6.10";
const RUNNER_BRIDGE = "br-6f9a0c1d2e4b";

function delivered(packet: Packet): Verdict {
  if (evaluateChain(chain("prerouting"), packet) === "drop") return "drop";
  return evaluateChain(chain("input"), packet);
}

function forwarded(packet: Packet): Verdict {
  if (evaluateChain(chain("prerouting"), packet) === "drop") return "drop";
  return evaluateChain(chain("forward"), packet);
}

const toHost = (flow: Pick<Packet, "daddr" | "protocol" | "dport"> & Partial<Packet>): Packet =>
  ({ iifname: RUNNER_BRIDGE, saddr: RUNNER, daddrIsLocal: true, ctState: "new", ...flow });

const onward = (daddr: string, extra: Partial<Packet> = {}): Packet =>
  ({ iifname: RUNNER_BRIDGE, oifname: "eth0", saddr: RUNNER, daddr, daddrIsLocal: false, ctState: "new", protocol: "tcp", dport: 443, ...extra });

describe("the runner and this host (K12 Section 2.4)", () => {
  for (const daddr of ["172.30.6.1", "172.30.0.1", "172.17.0.1", "203.0.113.7", "100.64.0.1"]) {
    test(`K12 the runner to the host address ${daddr} is dropped, new or established`, () => {
      expect(delivered(toHost({ daddr, protocol: "tcp", dport: 443 }))).toBe("drop");
      expect(delivered(toHost({ daddr, protocol: "tcp", dport: 22, ctState: "established" }))).toBe("drop");
    });
  }

  test("K12 the network and the denied set are the ones compose.yaml fixes", () => {
    const compose = readFileSync(join(import.meta.dir, "..", "..", "compose.yaml"), "utf8");
    const subnet = /^ {2}runner:\n^ {4}enable_ipv6: false\n^ {4}ipam:\n^ {6}config:\n^ {8}- subnet: \$\{ANIMA_RUNNER_SUBNET:-(\S+)\}$/m.exec(compose)?.[1];
    expect(ruleset.commands).toContain(`define runner_network = ${String(subnet)}`);
  });

  test("VPS-002 the hub and the other containers keep their access to the host", () => {
    const hub: Packet = { iifname: "br-3f9a0c1d2e4b", saddr: "172.30.3.2", daddr: "172.30.3.1", daddrIsLocal: true, ctState: "new", protocol: "tcp", dport: 443 };
    expect(delivered(hub)).toBe("accept");
  });
});

const DENIED = [
  "10.0.0.0", "10.0.0.1", "10.255.255.255",
  "100.64.0.0", "100.64.0.1", "100.100.100.100", "100.127.255.255",
  "127.0.0.0", "127.0.0.1", "127.255.255.255",
  "169.254.0.0", "169.254.169.254", "169.254.255.255",
  "172.16.0.0", "172.17.0.2", "172.30.0.10", "172.30.1.10", "172.30.3.10", "172.31.255.255",
  "192.168.0.0", "192.168.1.1", "192.168.255.255",
];
const JUST_OUTSIDE = ["9.255.255.255", "11.0.0.0", "100.63.255.255", "100.128.0.0", "126.255.255.255", "128.0.0.0", "169.253.255.255", "169.255.0.0", "172.15.255.255", "172.32.0.0", "192.167.255.255", "192.169.0.0"];

describe("the runner reaches the internet only (K12 Section 2.4)", () => {
  test("K12 the runner is not forwarded to the first or last address of any denied range, nor to a private or VPN address", () => {
    expect(DENIED.filter((daddr) => forwarded(onward(daddr)) !== "drop")).toEqual([]);
  });

  test("K12 the runner is forwarded to the addresses just outside the denied ranges, and to the internet", () => {
    expect(JUST_OUTSIDE.filter((daddr) => forwarded(onward(daddr)) !== "accept")).toEqual([]);
    for (const [daddr, protocol, dport] of [["1.1.1.1", "tcp", 443], ["8.8.8.8", "udp", 53], ["140.82.112.3", "tcp", 22]] as const) {
      expect(forwarded(onward(daddr, { protocol, dport }))).toBe("accept");
    }
  });

  test("K12 the runner sends nothing into the tailnet, even to a site subnet in a public range, and VPN devices stay closed", () => {
    expect(forwarded(onward("198.51.100.5", { oifname: "tailscale0" }))).toBe("drop");
    expect(forwarded(onward("100.64.0.2", { oifname: "tailscale0", dport: 22 }))).toBe("drop");
  });

  test("K12 an established packet from the runner outside the internet is dropped as well", () => {
    expect(forwarded(onward("10.10.0.5", { ctState: "established" }))).toBe("drop");
  });

  test("R-050 other containers keep their forwarding", () => {
    const hub = (daddr: string, extra: Partial<Packet> = {}): Packet =>
      ({ iifname: "br-1a2b3c4d5e6f", oifname: "tailscale0", saddr: "172.30.0.20", daddr, daddrIsLocal: false, ctState: "new", protocol: "tcp", dport: 3389, ...extra });
    expect(forwarded(hub("10.10.0.5"))).toBe("accept");
    expect(forwarded(hub("192.168.1.1"))).toBe("accept");
  });
});
