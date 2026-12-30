// The nodes of the link and a stand-in for the VPN of the desktop shell: generated, the same at each run (pure).
import type { Answers } from "../detail/answers.ts";

export const NODES = 200;
/** The cities of the globe (`centres` in `lib/vpn/exits/locations.ts`). */
export const CITIES = 33;
const REGIONS = ["ams", "atl", "blr", "bom", "cdg", "fra", "icn", "lax", "lhr", "nrt", "sgp", "syd"];
const CALLER = "bench-desktop";
const STATUS_ORIGIN = "https://hub.anima.ing";

/** Half of the nodes are rented servers with their city in the name; the others are computers of the person. */
export const nodeName = (at: number): string => (at % 2 === 0 ? `exit-${REGIONS[(at / 2) % REGIONS.length]}-node-${at}-${at.toString(16).padStart(8, "0")}` : `workstation-${at}`);

const nodeOf = (at: number, now: string): Record<string, unknown> => ({
  key: `node-key-${at}`, fingerprint: `fingerprint-${at}`, name: nodeName(at), address: `100.64.${Math.floor(at / 250)}.${1 + (at % 250)}`, path: at % 3 === 0 ? "RELAYED" : "DIRECT", relay: null,
  expiresAt: null, lastPresent: now, streams: at % 4, sentBytes: 1_000_000 + at, receivedBytes: 2_000_000 + at, lastHandshake: now,
});

export const vpnAnswers = (): Answers => ({
  LinkDevices: () => ({ linkDevices: Array.from({ length: NODES }, (_, at) => nodeOf(at, new Date().toISOString())) }),
  OpenInternetExit: () => ({ openInternetExit: "bench-exit" }),
});

/** Runs before the stand-in shell of the gallery, which it wraps: it answers at once and changes no route of this computer. */
export const VPN_SHELL = `(() => {
  localStorage.setItem('anima.vpn.last.${STATUS_ORIGIN}.extension', 'on');
  let status = { action: 'stop', value: '' };
  const own = {
    link_status: () => ({ joined: true, state: 'up', port: 47000, publicKey: '${CALLER}', path: 'direct' }),
    link_exit: ({ action, options }) => {
      if (action === 'connect') status = { action: 'connect', value: options.node, options: { ...options, session: 'bench-session' }, traffic: { seconds: 1, download: 2048, upload: 512, address: '192.0.2.1', latency: 20 } };
      if (action === 'stop') status = { action: 'stop', value: '' };
      return { ...status };
    },
  };
  let shell;
  Object.defineProperty(window, '__TAURI_INTERNALS__', {
    configurable: true,
    get: () => shell,
    set: (given) => { shell = { ...given, invoke: (command, args) => (own[command] === undefined ? given.invoke(command, args) : Promise.resolve(own[command](args ?? {}))) }; },
  });
})();`;
