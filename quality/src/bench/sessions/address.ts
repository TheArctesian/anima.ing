// The address of the stand-in device and the deny list that leaves only that address reachable for the hub (pure).

/** The first global IPv4 address of `ip -4 -o addr show scope global`; a docker bridge only when there is nothing else. */
export function pickLocalAddress(ipOutput: string): string | undefined {
  const found = ipOutput.split("\n").flatMap((line) => {
    const match = /^\d+:\s+(\S+)\s+inet\s+(\d+\.\d+\.\d+\.\d+)\//.exec(line);
    return match === null ? [] : [{ link: match[1] ?? "", address: match[2] ?? "" }];
  }).filter(({ address }) => !address.startsWith("127.") && !address.startsWith("169.254."));
  return (found.find(({ link }) => !link.startsWith("docker") && !link.startsWith("br-") && !link.startsWith("veth")) ?? found[0])?.address;
}

/**
 * The IPv4 networks that together hold every address except `address`, then all of IPv6: for each bit of the address,
 * the network that agrees up to that bit and differs at it. The hub's `ANIMA_PROBE_DENY` holds networks to refuse.
 */
export function denyAllExcept(address: string): string[] {
  const parts = address.split(".").map(Number);
  if (parts.length !== 4 || parts.some((part) => !Number.isInteger(part) || part < 0 || part > 255)) throw new Error(`bench: not an IPv4 address: ${address}`);
  const value = parts.reduce((total, part) => total * 256 + part, 0);
  const networks: string[] = [];
  for (let prefix = 1; prefix <= 32; prefix++) {
    const size = 2 ** (32 - prefix);
    const block = Math.floor(value / size);
    const network = (block % 2 === 0 ? block + 1 : block - 1) * size;
    networks.push(`${[network / 2 ** 24, (network / 2 ** 16) % 256, (network / 256) % 256, network % 256].map((part) => Math.floor(part)).join(".")}/${prefix}`);
  }
  return [...networks, "::/0"];
}

/** True when the list refuses `address` (pure): used to prove the list before the hub gets it. */
export function denies(list: string[], address: string): boolean {
  const target = address.split(".").reduce((total, part) => total * 256 + Number(part), 0);
  return list.some((entry) => {
    const [network = "", prefix = "0"] = entry.split("/");
    if (network.includes(":")) return false;
    const size = 2 ** (32 - Number(prefix));
    const base = network.split(".").reduce((total, part) => total * 256 + Number(part), 0);
    return Math.floor(target / size) === Math.floor(base / size);
  });
}
