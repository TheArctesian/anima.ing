import { notify, trayCommands, changeExit, type ExitStatus } from '$lib/desktop/link/exit';
import { readLink } from '$lib/desktop/link/shell';
import type { Hub } from '$lib/hub/hub';
import { linkApi, requestExit, type LinkDevice } from '$lib/link/api';
import { preferred } from '../exits/locations';
import { background, invalidate, fastest, online, preferences, read, remember, write } from './preferences';
import { cleanup } from './rentals';
import { settings } from './settings';

const messages = { connect: 'Connected', lost: 'Connection lost', blocked: 'Traffic blocked', stop: 'Disconnected' };

type Mode = 'tray' | 'quick' | 'backup' | 'resume' | 'rental';

function selectNode(origin: string, nodes: LinkDevice[], status: ExitStatus, mode: Mode) {
  const p = preferences(origin);
  const pending = read(origin, '.pending');
  return mode === 'backup' ? fastest(origin, nodes.filter((n) => p['trust.' + n.key] === 'on' && n.key !== status.options?.target))
    : mode === 'resume' ? nodes.find((n) => n.key === read(origin, '.resume'))
    : mode === 'rental' ? nodes.find((n) => n.name === pending)
    : p.quick === 'fastest' ? fastest(origin, nodes) : preferred(nodes, p.quick || read(origin, ''));
}

function starter(mode: Mode): { startedBy?: 'operator' } {
  return mode === 'tray' ? { startedBy: 'operator' } : {};
}

export async function start(hub: Hub, status: ExitStatus, cancelled: () => boolean, mode: Mode): Promise<boolean> {
  const origin = hub.address.origin;
  const opts = status.options;
  const local = await readLink();
  if (!local.ok || !local.value.publicKey || cancelled()) return false;
  const caller = local.value.publicKey;
  if (opts && (opts.hub !== origin || opts.caller !== caller)) return false;
  const result = await linkApi(hub).devices();
  if (!result.ok || cancelled()) return false;
  const nodes = online(result.value, caller);
  const p = preferences(origin);
  const pending = read(origin, '.pending');
  const node = selectNode(origin, nodes, status, mode);
  if (!node) return false;
  const secret = await requestExit(hub, node.key, caller);
  if (cancelled() || (mode === 'rental' && (!background(origin) || pending !== read(origin, '.pending')))) return false;
  const current = await changeExit('connect', secret, {
    session: '', ...(opts ?? settings(p)), hub: origin, caller, node: node.name, target: node.key, ...starter(mode),
  });
  remember(origin, current);
  write(origin, '', node.fingerprint);
  return true;
}

export function controls(hub: Hub) {
  const origin = hub.address.origin;
  let closed = false;
  let epoch = 0;
  let connecting = false;

  async function connect(status: ExitStatus, mode: 'tray' | 'quick' | 'resume' | 'rental'): Promise<void> {
    if (connecting || closed) return;
    const ticket = epoch;
    connecting = true;
    try {
      if (await start(hub, status, () => closed || epoch !== ticket, mode)) {
        write(origin, '.pause', '');
        write(origin, '.pending', '');
      } else if (mode === 'quick' || mode === 'tray') notify('No online exit available. Open System VPN to select a node.');
    } finally { connecting = false; }
  }

  async function command(value: string): Promise<void> {
    invalidate();
    if (value === 'stop') {
      epoch++;
      write(origin, '.pause', '');
      write(origin, '.pending', '');
      return;
    }
    const status = await changeExit('status');
    if (closed || (status.options && status.options.hub !== origin)) return;
    epoch++;
    if (value === 'connect') {
      await connect(status, 'tray');
      return;
    }
    if (!['5', '15', '60'].includes(value) || !status.options) return;
    await changeExit('stop');
    write(origin, '.pending', '');
    write(origin, '.resume', status.options?.target ?? '');
    write(origin, '.pause', String(Date.now() + Number(value) * 60000));
  }

  const off = trayCommands(command);
  const tick = observe(origin, connect);

  return { tick, stop: () => { closed = true; off(); } };
}

function observe(origin: string, connect: (status: ExitStatus, mode: 'quick' | 'resume' | 'rental') => Promise<void>) {
  let last = '';
  let first = true;
  let skipWifi = false;
  let network = '';
  let nextWifi = 0;
  let nextSweep = 0;
  let cleaning = false;
  async function checkWifi(status: ExitStatus, trusted: string): Promise<void> {
    if (Date.now() < nextWifi) return;
    nextWifi = Date.now() + 15000;
    const ssid = (await changeExit('wifi')).value;
    const changed = ssid && network !== ssid;
    const suppressed = skipWifi;
    skipWifi = false;
    network = ssid;
    if (!suppressed && changed && !trusted.split(',').map((s) => s.trim()).includes(ssid)) await connect(status, 'quick');
  }

  function update(status: ExitStatus, notifications: string, now: number): void {
    const mark = status.action + status.value;
    if (mark !== last && notifications === 'on' && (last || status.action !== 'stop')) notify(messages[status.action]);
    if (status.action === 'stop' && last && last !== mark) skipWifi = true;
    const changed = mark !== last;
    last = mark;
    remember(origin, status);
    if (!cleaning && (now >= nextSweep || changed)) {
      nextSweep = now + 30000;
      cleaning = true;
      void cleanup(origin, status).finally(() => { cleaning = false; });
    }
  }

  function waitingForRental(now: number): boolean {
    return background(origin) && !!read(origin, '.pending') && Number(read(origin, '.deadline')) > now;
  }

  async function tick(status: ExitStatus): Promise<void> {
    if (status.options && status.options.hub !== origin) return;
    const p = preferences(origin);
    const now = Date.now();
    update(status, p.notifications, now);
    const launch = first && p.startup === 'on';
    first = false;
    if (status.action === 'connect') {
      write(origin, '.pause', '');
      write(origin, '.pending', '');
      return;
    }
    if (status.options) return;
    if (status.action === 'blocked') {
      if (p.autoReconnect !== 'off' && read(origin, '.resume')) await connect(status, 'resume');
      return;
    }
    const pause = Number(read(origin, '.pause'));
    if (pause > now) return;
    if (pause) return connect(status, 'resume');
    if (waitingForRental(now)) return connect(status, 'rental');
    if (launch) return connect(status, 'quick');
    if (p.wifi === 'on') await checkWifi(status, p.trustedWifi ?? '');
  }
  return tick;
}
