// The sub-commands of the harness for the gateway: its start (W1), the opening of a VNC (W2), of an RDP (W3) and of a passed-on desktop (W8),
// and a live desktop: typing (W4), input during a video (W5), a scroll (W6), a change of the whole screen (W7), a video (W9), changes in RDP
// (W10), a slow link (W11), a new size of the client's window (W12), the clipboard (W13), a desktop that nobody uses (W14) and the memory of a
// session (W15). W16 is the memory of the gateway with no session. W17 counts the bytes of a line of text. The route proxy: its start (W18),
// one small page (W19), a page with many files (W20), a large download (W21), a WebSocket (W22), a UDP stream (W23) and the redirect to
// https:// (W24), a new name (W25), one more read of its table (W26) and its memory (W27). Then a desktop
// that cannot be opened (W28), and the clipboard (W29) and the memory (W30) of an RDP session.
import type { Command } from "../command.ts";
import { vncTypeWhileBusy } from "./live/input/busy-input.ts";
import { vncScroll, vncWindowChange } from "./live/changes.ts";
import { clipboard } from "./live/input/clipboard.ts";
import { rdpClipboard } from "./live/input/rdp-clipboard.ts";
import { idleSession } from "./upkeep/idle.ts";
import { rdpSessionMemory } from "./upkeep/rdp-session-memory.ts";
import { sessionMemory } from "./upkeep/session-memory.ts";
import { rdpChange } from "./live/rdp-change.ts";
import { resize } from "./live/resize.ts";
import { slowLink } from "./live/slow-link.ts";
import { textLineBytes } from "./live/text-line.ts";
import { vncType } from "./live/input/typing.ts";
import { vncVideo } from "./live/video.ts";
import { listenerMemory } from "./upkeep/listener-memory.ts";
import { passedOnOpen } from "./passed-on.ts";
import { rdpOpen } from "./rdp-open.ts";
import { openFails } from "./refused/open-fails.ts";
import { proxyRequest } from "./route-proxy/request.ts";
import { proxyStart } from "./route-proxy/start.ts";
import { proxyDatagrams } from "./route-proxy/traffic/datagrams.ts";
import { proxyDownload } from "./route-proxy/traffic/download.ts";
import { proxyLiveConnection } from "./route-proxy/traffic/live-connection.ts";
import { proxyPage } from "./route-proxy/traffic/page.ts";
import { proxyRedirect } from "./route-proxy/traffic/redirect.ts";
import { proxyMemory } from "./route-proxy/upkeep/memory.ts";
import { proxyNewName } from "./route-proxy/upkeep/new-name.ts";
import { proxyRefresh } from "./route-proxy/upkeep/refresh.ts";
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
  "w13-clipboard": clipboard,
  "w14-idle-session": idleSession,
  "w15-session-memory": sessionMemory,
  "w16-listener-memory": listenerMemory,
  "w17-text-line": textLineBytes,
  "w18-proxy-start": proxyStart,
  "w19-proxy-request": proxyRequest,
  "w20-proxy-page": proxyPage,
  "w21-proxy-download": proxyDownload,
  "w22-proxy-live-connection": proxyLiveConnection,
  "w23-proxy-datagrams": proxyDatagrams,
  "w24-proxy-redirect": proxyRedirect,
  "w25-proxy-new-name": proxyNewName,
  "w26-proxy-refresh": proxyRefresh,
  "w27-proxy-memory": proxyMemory,
  "w28-open-fails": openFails,
  "w29-rdp-clipboard": rdpClipboard,
  "w30-rdp-session-memory": rdpSessionMemory,
};
