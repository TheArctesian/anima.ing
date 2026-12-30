import { automatic, watchAutomatic } from '$lib/devices/enrollment/automatic';
import type { ApplicationsTurn } from '$lib/desktop/applications/applications';
import { recallHostingSetup, setUpHosting } from '$lib/desktop/applications/setup.svelte';
import { readCloudDevice } from '$lib/desktop/cloud/device';
import { thisLinkAddress, type LinkAddress } from '$lib/desktop/link/identity';
import { readLink } from '$lib/desktop/link/shell';
import { devicesApi } from '$lib/devices/client';
import { enrolComputerOnOwnHub } from '$lib/devices/enrollment/own-hub-computer';
import { hubIsHosted } from '$lib/hosted/mark';
import { comparable, type DeviceEnrolment } from '$lib/hosted/this-computer';
import type { MetricsSource } from '$lib/hub/generated/graphql';
import { isOnThisComputer, type Hub, type HubResult } from '$lib/hub/hub';
import { linkApi } from '$lib/link/api';
import { metricsApi } from '$lib/metrics/api';
import { warnToProcessLog } from '../process-log';
import { readThisMachine, type ThisMachine } from '../this-machine';
import {
  daemonBundled,
  daemonKeychainWaits,
  daemonLeftOlder,
  daemonPrecedence,
  installDaemon,
  leavesNoDaemon,
  type DaemonPrecedence,
  type DaemonShellProblem,
  type DaemonShellResult,
} from './shell';

export interface HubDevice {
  readonly id: string;
  readonly host: string;
  readonly metricsSource: MetricsSource;
}

/** Where the hub knows this computer: its link address behind the link, else its VPN address (HMD-044, R-060). */
export type HereAddress = LinkAddress | 'not-on-the-vpn';

export interface DaemonHereParts {
  readonly bundled: () => Promise<boolean>;
  readonly address: () => Promise<HereAddress>;
  readonly devices: () => Promise<HubResult<readonly HubDevice[]>>;
  /** Adds this computer to the devices of a hub of the person (R-382); a hosted hub has none, its Devices page adds it (HMD-044). */
  readonly add?: () => Promise<DeviceEnrolment>;
  /** The code works once. */
  readonly recover?: (deviceId: string) => Promise<{ readonly code: string } | null>;
  /** Whether the update of this start left no daemon running for a device that the hub still accepts (HMD-055). */
  readonly stopped?: (deviceId: string) => Promise<boolean>;
  readonly enrol: (deviceId: string) => Promise<HubResult<{ readonly code: string }>>;
  readonly install: (code: string, origin: string) => Promise<DaemonShellResult>;
  /** Makes a computer that is new to the hub a hosting node, and shows a failure; its person turns that off in Settings. */
  readonly host?: () => Promise<ApplicationsTurn>;
  readonly origin: string;
  /** No part lets the device of the hub decide, as before R-764. */
  readonly precedence?: () => Promise<DaemonPrecedence>;
  /** No part means the daemon never waits for the person in the macOS Keychain. */
  readonly keychainWaits?: () => Promise<boolean>;
  readonly wait?: (milliseconds: number) => Promise<void>;
  /** Each line is fixed text and a fixed code: never a name, an address or the code. */
  readonly log?: (line: string) => void;
}

export type NotFound = Extract<HereAddress, string> | 'device-list-not-read' | 'not-a-device-yet' | 'ambiguous-device' | 'device-not-added';

/** The install can start before this computer is a device (HMD-044) or the link has a daemon socket (HMD-058). */
const TRIES = 5;
const WAIT_MS = 30_000;
const timer = (milliseconds: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, milliseconds));

export type DaemonHere =
  | { readonly kind: 'disabled' }
  | { readonly kind: 'installed' }
  | { readonly kind: 'present' }
  | { readonly kind: 'needs-you' }
  | { readonly kind: 'not-ready' }
  | { readonly kind: 'failed'; readonly step: 'enrol' | DaemonShellProblem };

export type FindHereParts = Pick<DaemonHereParts, 'address' | 'devices'>;

export async function deviceHere(parts: FindHereParts): Promise<HubDevice | NotFound> {
  const here = await parts.address();
  if (typeof here === 'string') return here;
  const devices = await parts.devices();
  if (!devices.ok) return 'device-list-not-read';
  const mine = comparable(here.address);
  const matches = devices.value.filter((device) => comparable(device.host) === mine);
  if (matches.length > 1) return 'ambiguous-device';
  return matches[0] ?? 'not-a-device-yet';
}

interface Turn {
  readonly did: DaemonHere;
  readonly again: boolean;
  readonly note: string;
}

/** On a hub of the person the app first adds this computer as a device (R-382). */
async function deviceOrAdded(parts: DaemonHereParts): Promise<HubDevice | NotFound> {
  const device = await deviceHere(parts);
  if (device !== 'not-a-device-yet' || parts.add === undefined) return device;
  const added = await parts.add();
  if (added !== 'added' && added !== 'already-added') return 'device-not-added';
  parts.log?.('the daemon of this computer: this computer is a device of the hub now');
  return deviceHere(parts);
}

/** The turn of a computer whose daemon the hub knows; `null` when only a new enrolment starts its daemon again. */
async function enrolledTurn(parts: DaemonHereParts, deviceId: string): Promise<Turn | null> {
  // The answer comes when the update ended, so no install here meets the update's claim.
  const stopped = (await parts.stopped?.(deviceId)) ?? false;
  const recovery = await parts.recover?.(deviceId);
  if (recovery) return installCode(parts, recovery.code);
  return stopped ? null : { did: { kind: 'present' }, again: false, note: 'no expired enrollment to recover' };
}

async function turn(parts: DaemonHereParts): Promise<Turn> {
  const device = await deviceOrAdded(parts);
  if (typeof device === 'string') return { did: { kind: 'not-ready' }, again: true, note: `not ready (${device})` };
  // The daemon that each channel shares goes with the nightly while its link serves it (R-764).
  const precedence = (await parts.precedence?.()) ?? 'as-before';
  if (precedence === 'leave') return { did: { kind: 'present' }, again: false, note: 'the daemon goes with the app of a channel that comes first' };
  if (device.metricsSource === 'DAEMON' && precedence !== 'take') {
    const kept = await enrolledTurn(parts, device.id);
    if (kept !== null) return kept;
    parts.log?.('the daemon of this computer: the update left no daemon running, so this computer enrols again');
  }
  // The code goes to the shell and nowhere else (LOG-007); a code the shell does not use expires at the hub.
  const made = await parts.enrol(device.id);
  if (!made.ok) return { did: { kind: 'failed', step: 'enrol' }, again: false, note: 'the hub made no enrolment code' };
  const installed = await installCode(parts, made.value.code);
  if (installed.did.kind === 'installed' && device.metricsSource !== 'DAEMON') void hostByDefault(parts);
  return installed;
}

/** Nothing waits for this: the password window and an install of Docker can take many minutes. */
async function hostByDefault({ host, log }: DaemonHereParts): Promise<void> {
  if (host === undefined) return;
  const done = await host().catch(() => null);
  const result = done?.ok ? 'on' : done?.declined ? 'off: the password window was closed' : 'off: the setup failed';
  log?.(`the daemon of this computer: Manage applications is ${result}`);
}

async function installCode(parts: DaemonHereParts, code: string): Promise<Turn> {
  const done = await parts.install(code, parts.origin);
  if (done.ok) return { did: { kind: 'installed' }, again: false, note: 'installed' };
  const waiting = done.problem === 'origin';
  const note = waiting ? 'the link has no socket for the daemon yet' : `the shell did not install it (${done.problem})`;
  return { did: { kind: 'failed', step: done.problem }, again: waiting, note };
}

/** The first answer serves each later call. */
function once<T>(run: () => Promise<T>): () => Promise<T> {
  let first: Promise<T> | undefined;
  return () => (first ??= run());
}

async function install(given: DaemonHereParts): Promise<DaemonHere> {
  const log = given.log ?? ((): void => undefined);
  if (!(await given.bundled())) {
    log('the daemon of this computer: this build carries no daemon');
    return { kind: 'not-ready' };
  }
  // The app adds this computer once for each start; a hub that refused the add is not asked again until the next start.
  const parts = given.add === undefined ? given : { ...given, add: once(given.add) };
  // An origin failure happens before the shell can redeem the recovery code.
  // The hub will not issue a replacement while this code is pending.
  const recovery = parts.recover;
  const pending = new Map<string, { readonly code: string }>();
  const guarded = !recovery ? parts : { ...parts, recover: async (deviceId: string) => {
    const code = pending.get(deviceId) ?? await recovery(deviceId);
    if (code) pending.set(deviceId, code);
    return code;
  } };
  for (let attempt = 1; ; attempt += 1) {
    const { did, again, note } = await turn(guarded);
    const last = !again || attempt >= TRIES;
    // Each turn is in the log, so that a start that ends with no metrics shows where it stopped.
    log(`the daemon of this computer: try ${String(attempt)} of ${String(TRIES)}: ${note}${last ? '' : '; it looks again in 30 s'}`);
    if (last) return await waitsForYou(did, parts, log);
    await (parts.wait ?? timer)(WAIT_MS);
  }
}

async function waitsForYou(did: DaemonHere, parts: DaemonHereParts, log: (line: string) => void): Promise<DaemonHere> {
  if (did.kind !== 'installed' && did.kind !== 'present') return did;
  if (!(await parts.keychainWaits?.())) return did;
  log('the daemon of this computer waits for you to allow it in the Keychain');
  return { kind: 'needs-you' };
}

/** A second page that opens meanwhile waits for this install, so one code is made, not two. */
let running: Promise<DaemonHere> | null = null;
/** The app tries once for each start (HMD-053). */
let tried = false;

/** Installs with no question and fails quietly (HMD-053, R-240); the enrolment code is never shown, stored or logged. */
export function installDaemonHere(parts: DaemonHereParts): Promise<DaemonHere> {
  if (tried && running === null) return Promise.resolve({ kind: 'not-ready' });
  running ??= install(parts)
    .catch((): DaemonHere => ({ kind: 'failed', step: 'failed' }))
    .finally(() => {
      tried = true;
      running = null;
    });
  return running;
}

/** On each hub, not only a hosted hub, the app installs the daemon of this computer at the sign-in and at each start (R-382, HMD-053). */
export function installDaemonOnThisComputer(hub: Hub, show: (did: DaemonHere | 'installing') => void, signal?: AbortSignal): Promise<DaemonHere> {
  const allowed = () => !signal?.aborted && automatic(hub.address.origin);
  if (!allowed()) return Promise.resolve({ kind: 'not-ready' });
  show('installing');
  // A hosted hub has no VPN (R-222): the app finds this computer there only through the link.
  const hosted = hubIsHosted(hub.address.origin);
  const machine = keptMachine(() => readThisMachine(hub));
  const done = installDaemonHere({
    bundled: daemonBundled,
    wait: async (ms) => {
      if (!allowed()) throw new Error('Enrollment stopped');
      await pause(ms, signal);
    },
    address: hosted || isOnThisComputer(hub.address) ? () => thisLinkAddress(hub) : () => vpnAddress(machine),
    devices: () => devicesApi(hub).deviceHosts(),
    add: () => allowed()
      ? addToOwnHub(hub, hosted ? async () => null : machine, allowed)
      : Promise.resolve('failed'),
    recover: (deviceId) => allowed() ? metricsApi(hub).recoverExpired(deviceId) : Promise.resolve(null),
    stopped: (deviceId) => updateStoppedIt(hub, deviceId),
    enrol: (deviceId) => allowed() ? metricsApi(hub).enrolDaemon(deviceId)
      : Promise.resolve({ ok: false, error: { code: 'FORBIDDEN', message: 'Automatic enrollment is off.' } }),
    install: (code, origin) => allowed() ? installDaemon(code, origin)
      : Promise.resolve({ ok: false, problem: 'unavailable', message: 'Automatic enrollment is off.' }),
    host: () => allowed() ? setUpHosting() : Promise.reject(new Error('Enrollment stopped')),
    origin: hub.address.origin,
    precedence: daemonPrecedence,
    keychainWaits: daemonKeychainWaits,
    log: warnToProcessLog,
  });
  void done.then((did) => {
    if (!allowed()) return;
    show(did);
    // A computer that reported before is not set up again by itself: its unfinished setup shows a notice.
    if (did.kind === 'present') void recallHostingSetup();
  });
  return done;
}

/**
 * A token that a person revoked at the hub is never replaced here: the daemon also deletes its token after a
 * refusal, and the hub then keeps no version for the device (MET-013, D-7).
 */
async function updateStoppedIt(hub: Hub, deviceId: string): Promise<boolean> {
  if (!leavesNoDaemon(await daemonLeftOlder())) return false;
  const status = await metricsApi(hub).daemonStatus(deviceId);
  return status.ok && typeof status.value?.daemonVersion === 'string';
}

function pause(ms: number, signal?: AbortSignal): Promise<void> {
  if (!signal) return timer(ms);
  return new Promise((resolve, reject) => {
    const timeout = setTimeout(() => {
      signal.removeEventListener('abort', cancel);
      resolve();
    }, ms);
    function cancel() {
      clearTimeout(timeout);
      reject(new Error('Enrollment stopped'));
    }
    signal.addEventListener('abort', cancel, { once: true });
  });
}

/** One attempt per signed-in session or explicit opt-in. An older shell
 * operation drains before a new identity can request a code. */
export function watchEnrollment(hub: Hub, show: (did: DaemonHere | 'installing') => void) {
  let active: AbortController | undefined;
  const stop = watchAutomatic(hub.address.origin, (enabled) => {
    active?.abort();
    if (!enabled) { show({ kind: 'disabled' }); return; }
    const owner = new AbortController();
    active = owner;
    void (async () => {
      while (running) await running;
      if (owner.signal.aborted) return;
      tried = false;
      await installDaemonOnThisComputer(hub, show, owner.signal);
    })();
  });
  return () => {
    active?.abort();
    stop();
  };
}

/** A read that found this computer serves the whole install: each read runs the VPN client, which can start a Tailscale that the person quit (DEF-005). */
function keptMachine(read: () => Promise<ThisMachine | null>): () => Promise<ThisMachine | null> {
  let kept: ThisMachine | null = null;
  return async () => (kept ??= await read());
}

async function vpnAddress(machine: () => Promise<ThisMachine | null>): Promise<HereAddress> {
  const read = await machine();
  return read === null ? 'not-on-the-vpn' : { address: read.vpnAddress };
}

function addToOwnHub(hub: Hub, machine: () => Promise<ThisMachine | null>, allowed: () => boolean): Promise<DeviceEnrolment> {
  const devices = devicesApi(hub);
  return enrolComputerOnOwnHub(hub.address.origin, {
    machine,
    device: readCloudDevice,
    hosts: devices.hosts,
    sites: devices.sites,
    createSite: (...args) => { if (!allowed()) throw new Error('Enrollment stopped'); return devices.createSite(...args); },
    createDevice: (input) => { if (!allowed()) throw new Error('Enrollment stopped'); return devices.create(input); },
    link: readLink,
    linkDevices: linkApi(hub).devices,
  });
}

/** The link only: the watch of the Keychain and the removal never run the VPN client (DEF-005). */
export function findHereParts(hub: Hub): FindHereParts {
  return {
    address: () => thisLinkAddress(hub),
    devices: () => devicesApi(hub).deviceHosts(),
  };
}

export function forgetDaemonHere(): void {
  tried = false;
  running = null;
}
