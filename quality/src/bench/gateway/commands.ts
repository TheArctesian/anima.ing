// The sub-commands of the harness for the gateway: its start (W1) and the opening of a VNC (W2) and of an RDP desktop (W3).
import type { Command } from "../command.ts";
import { rdpOpen } from "./rdp-open.ts";
import { gatewayStart } from "./start.ts";
import { vncOpen } from "./vnc-open.ts";

export const commands: Record<string, Command> = {
  "w1-gateway-start": gatewayStart,
  "w2-vnc-open": vncOpen,
  "w3-rdp-open": rdpOpen,
};
