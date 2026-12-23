import { describe, expect, test } from "bun:test";
import { denies, denyAllExcept, pickLocalAddress } from "../../src/bench/sessions/address.ts";
import { sshdConfig } from "../../src/bench/sessions/sshd.ts";

const IP = [
  "2: wlp192s0    inet 192.168.4.49/24 brd 192.168.4.255 scope global dynamic wlp192s0",
  "5: docker0    inet 172.17.0.1/16 brd 172.17.255.255 scope global docker0",
].join("\n");

describe("stand-in address", () => {
  test("a physical link comes before a docker bridge, and loopback is never picked", () => {
    expect(pickLocalAddress(IP)).toBe("192.168.4.49");
    expect(pickLocalAddress("5: docker0    inet 172.17.0.1/16 scope global docker0")).toBe("172.17.0.1");
    expect(pickLocalAddress("1: lo    inet 127.0.0.1/8 scope host lo")).toBeUndefined();
  });
});

describe("deny all except the stand-in", () => {
  const list = denyAllExcept("192.168.4.49");

  test("the address itself passes, and each neighbour, TEST-NET and the metadata address are refused", () => {
    expect(denies(list, "192.168.4.49")).toBe(false);
    for (const other of ["192.168.4.48", "192.168.4.50", "192.0.2.1", "198.51.100.7", "203.0.113.9", "10.0.0.1", "169.254.169.254", "255.255.255.255", "0.0.0.0"]) {
      expect(denies(list, other)).toBe(true);
    }
  });

  test("an address with a high first octet is handled (no 32-bit sign wrap)", () => {
    const high = denyAllExcept("200.1.2.3");
    expect(denies(high, "200.1.2.3")).toBe(false);
    expect(denies(high, "200.1.2.2")).toBe(true);
    expect(denies(high, "72.1.2.3")).toBe(true);
    expect(high).toContain("::/0");
  });

  test("a value that is not an IPv4 address is refused", () => {
    expect(() => denyAllExcept("not-an-address")).toThrow();
  });
});

describe("sshd config", () => {
  test("it listens on the given address and port only, and forces the ready banner", () => {
    const config = sshdConfig("/d", "192.168.4.49", 18481, "/usr/libexec/sftp-server");
    expect(config).toContain("ListenAddress 192.168.4.49\n");
    expect(config).toContain("Port 18481\n");
    expect(config).toContain("PasswordAuthentication no\n");
    expect(config).toContain("; printf 'ready");
    expect(config).toContain("Subsystem sftp /usr/libexec/sftp-server\n");
  });
});
