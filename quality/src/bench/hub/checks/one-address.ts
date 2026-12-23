// The deny list that leaves the hub one address to probe (pure).

/** The networks that hold each IPv4 address but `address`, and all of IPv6, as `ANIMA_PROBE_DENY` takes them. */
export function allBut(address: string): string {
  const bytes = address.split(".").map(Number);
  if (bytes.length !== 4 || bytes.some((byte) => !Number.isInteger(byte) || byte < 0 || byte > 255)) throw new Error(`bench: ${address} is not an IPv4 address`);
  const value = bytes.reduce((total, byte) => total * 256 + byte, 0);
  const networks = Array.from({ length: 32 }, (_, i) => {
    const size = 2 ** (31 - i);
    const own = Math.floor(value / size);
    const other = (own % 2 === 0 ? own + 1 : own - 1) * size;
    return `${[24, 16, 8, 0].map((shift) => Math.floor(other / 2 ** shift) % 256).join(".")}/${i + 1}`;
  });
  return [...networks, "::/0"].join(",");
}
