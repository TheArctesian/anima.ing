// The sub-commands of the harness for the gateway: its start (W1), the opening of a VNC (W2), of an RDP (W3) and of a passed-on desktop (W8),
// and a live desktop: typing (W4), input during a video (W5), a scroll (W6), a change of the whole screen (W7), a video (W9), changes in RDP
// (W10), a slow link (W11) and a new size of the client's window (W12).
import type { Command } from "../command.ts";
import { vncTypeWhileBusy } from "./live/busy-input.ts";
import { vncScroll, vncWindowChange } from "./live/changes.ts";
import { rdpChange } from "./live/rdp-change.ts";
import { resize } from "./live/resize.ts";
import { slowLink } from "./live/slow-link.ts";
import { vncType } from "./live/typing.ts";
import { vncVideo } from "./live/video.ts";
import { passedOnOpen } from "./passed-on.ts";
import { rdpOpen } from "./rdp-open.ts";
import { gatewayStart } from "./start.ts";
import { vncOpen } from "./vnc-open.ts";

export const commands: Record<string, Command> = {
  "w1-gateway-start": gatewayStart,
  "w2-vnc-open": vncOpen,
  "w3-rdp-open": rdpOpen,
  "w4-vnc-type": vncType,
  "w5-vnc-type-while-busy": vncTypeWhileBusy,
  "w6-vnc-scroll": vncScroll,
  "w7-vnc-window-change": vncWindowChange,
  "w8-passed-on-open": passedOnOpen,
  "w9-vnc-video": vncVideo,
  "w10-rdp-change": rdpChange,
  "w11-slow-link": slowLink,
  "w12-resize": resize,
};
