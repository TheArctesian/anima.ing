import type { Fixtures, Row } from '../synthetic/fixtures';

/** The invented fleet of the design environment. Edit a row and reload the page: the hub starts again by itself. */

const SITE = '0190a000-0000-7000-8111-000000000001';
const VNC_WARNING = ['UNENCRYPTED_VNC'];

interface Usage {
  readonly cpu: number;
  readonly memory: number;
  readonly disk?: number;
  readonly vram?: number;
}

interface Machine {
  readonly name: string;
  readonly os: string;
  readonly kind: string;
  readonly host: string;
  readonly distribution?: string;
  readonly down?: string;
  readonly uptime?: number;
  readonly usage?: Usage;
  readonly battery?: number;
  readonly ways?: readonly ('ssh' | 'rdp' | 'vnc')[];
  readonly tags?: readonly string[];
  readonly place: readonly [name: string, latitude: number, longitude: number];
}

const HOME = ['Lisbon', 38.72, -9.14] as const;
const OFFICE = ['Berlin', 52.52, 13.4] as const;
const RACK = ['New York', 40.71, -74.01] as const;
const HUB_BYTES = 0.4 * 1024 ** 3;

/** The computer that the page stands in for: the row with "This Mac". */
export const THIS_HOST = 'fd00:4e49:4d41:1::4715';

const MACHINES: readonly Machine[] = [
  { name: 'workbench', os: 'LINUX', distribution: 'fedora', kind: 'workstation', host: 'fd00:4e49:4d41:1::2168', down: 'no push received', uptime: 0.0049, ways: ['ssh', 'vnc'], tags: ['lab'], place: OFFICE },
  { name: 'Hub', os: 'LINUX', distribution: 'debian', kind: 'hub', host: 'localhost', usage: { cpu: 4, memory: 26.7 }, place: RACK },
  { name: 'Ann’s MacBook Pro', os: 'MACOS', kind: 'workstation', host: THIS_HOST, uptime: 0.0806, usage: { cpu: 54, memory: 83, disk: 88 }, battery: 81, ways: ['ssh', 'vnc'], tags: ['mac'], place: HOME },
  { name: 'Ann’s MacBook Pro (2)', os: 'MACOS', kind: 'workstation', host: 'fd00:4e49:4d41:1::981', ways: ['ssh', 'vnc'], tags: ['mac'], place: HOME },
  { name: 'android-tab', os: 'ANDROID', kind: 'phone', host: 'fd00:4e49:4d41:1::7f42', usage: { cpu: 0.55, memory: 50, disk: 28 }, battery: 84, place: HOME },
  { name: 'anima-node-1', os: 'LINUX', distribution: 'anima', kind: 'server', host: 'fd00:4e49:4d41:1::93bb', usage: { cpu: 13, memory: 35, disk: 3 }, battery: 100, ways: ['ssh', 'rdp', 'vnc'], tags: ['node'], place: OFFICE },
  { name: 'anima-node-2', os: 'LINUX', distribution: 'anima', kind: 'server', host: 'fd00:4e49:4d41:1::6054', usage: { cpu: 4, memory: 29, disk: 3, vram: 19 }, battery: 100, ways: ['ssh', 'rdp', 'vnc'], tags: ['node', 'gpu'], place: OFFICE },
  { name: 'games', os: 'LINUX', distribution: 'bazzite', kind: 'workstation', host: 'fd00:4e49:4d41:1::b554', usage: { cpu: 1, memory: 31, vram: 10 }, ways: ['ssh', 'vnc'], tags: ['gpu'], place: HOME },
  { name: 'iPad', os: 'IPADOS', kind: 'tablet', host: 'fd00:4e49:4d41:1::2c3a', usage: { cpu: 8, memory: 72 }, place: HOME },
  { name: 'iphone-old', os: 'OTHER', kind: 'phone', host: 'fd00:4e49:4d41:1::5b9b', usage: { cpu: 3, memory: 63 }, place: HOME },
  { name: 'pop-desk', os: 'LINUX', distribution: 'pop', kind: 'workstation', host: 'fd00:4e49:4d41:1::6a57', usage: { cpu: 6, memory: 38, vram: 9 }, ways: ['ssh', 'vnc'], tags: ['gpu'], place: OFFICE },
];

const idOf = (index: number, block: number): string => `0190a000-0000-7000-${String(block)}-${String(index + 1).padStart(12, '0')}`;
const deviceId = (index: number): string => idOf(index, 8112);
const checkId = (index: number): string => idOf(index, 8113);

function readingsOf({ usage }: Machine): Row | null {
  if (usage === undefined) return null;
  const { cpu, memory, disk = null, vram = null } = usage;
  const vramGpu = vram === null ? null : { index: 0, name: 'GeForce RTX 4080', vendor: 'NVIDIA', hasVram: true };
  return { at: new Date().toISOString(), cpuPercent: cpu, memoryPercent: memory, diskPercent: disk, diskMount: disk === null ? null : '/', otherDrives: 0, vramPercent: vram, vramGpu };
}

function deviceRow(machine: Machine, index: number): Row {
  const has = (way: 'ssh' | 'rdp' | 'vnc'): boolean => machine.ways?.includes(way) ?? false;
  const key = { algorithm: 'ssh-ed25519', fingerprintSha256: 'ZGVzaWduLWV4YW1wbGUta2V5', firstSeenAt: '2026-10-01T09:00:00Z' };
  return {
    id: deviceId(index), siteId: SITE, name: machine.name, host: machine.host, ip: machine.host.includes(':') ? machine.host : null, kind: machine.kind,
    os: machine.os, distribution: machine.distribution ?? null, tags: machine.tags ?? [], maintenance: false, macAddress: null,
    status: machine.down === undefined ? 'UP' : 'DOWN', uptime: machine.uptime ?? 1, metricsSource: 'DAEMON',
    readings: readingsOf(machine), gpus: [], webInterfaces: [], expectedOfflineUntil: null,
    batteries: machine.battery === undefined ? [] : [{ name: 'BAT0', state: machine.battery === 100 ? 'FULL' : 'DISCHARGING' }],
    accessWarnings: has('vnc') ? VNC_WARNING : [],
    transfer: { upload: true, download: true, copy: true, paste: true },
    ssh: { enabled: has('ssh'), port: 22, username: 'ann', hostKey: has('ssh') ? key : null },
    rdp: { enabled: has('rdp'), port: 3389 },
    vnc: { enabled: has('vnc'), port: 5900, username: 'ann' },
  };
}

function checkRow(machine: Machine, index: number): Row {
  const status = machine.down === undefined ? 'UP' : 'DOWN';
  return { id: checkId(index), deviceId: deviceId(index), name: 'Daemon report', type: 'PUSH', config: { push: {} }, status, message: machine.down ?? null };
}

/** The newest 50 beats, one each minute, newest first. */
export function beatsOf(check: Row, now: Date): Row[] {
  const { status, message } = check;
  return Array.from({ length: 50 }, (_, minute) => ({
    at: new Date(now.getTime() - minute * 60_000).toISOString(), status, responseTimeMs: status === 'UP' ? 12 + (minute % 7) : null, message,
  }));
}

/** One open session, and older ones that ended after 40 minutes. */
function sessionRow(index: number, order: number, endReason: string | null): Row {
  const started = Date.now() - 720_000 - order * 9_000_000;
  return {
    id: idOf(order, 8114), deviceId: deviceId(index), deviceName: MACHINES[index]?.name, protocol: order % 2 === 0 ? 'SSH' : 'VNC', operatorName: 'ann',
    startedAt: new Date(started).toISOString(), endedAt: endReason === null ? null : new Date(started + 2_400_000).toISOString(), endReason, clientAddr: THIS_HOST,
  };
}

const RANGES = [['HOUR', 60, 60_000], ['DAY', 96, 900_000], ['WEEK', 84, 7_200_000]] as const;

/** A quiet line round the current reading, for each range of the metric charts. */
function historyOf(machine: Machine, index: number): Row[] {
  if (machine.usage === undefined) return [];
  const { cpu, memory, disk, vram } = machine.usage;
  const lines = [['CPU_PERCENT', cpu, 0.35], ['MEMORY_PERCENT', memory, 0.06], ['DISK_PERCENT', disk, 0.01], ['VRAM_PERCENT', vram, 0.2]] as const;
  const series = RANGES.flatMap(([range, count, step]) => lines.flatMap(([kind, value, swing]) => (value === undefined ? [] : [{
    kind, range, label: kind === 'DISK_PERCENT' ? '/' : '',
    points: Array.from({ length: count }, (_, at) => ({
      at: new Date(Date.now() - (count - 1 - at) * step).toISOString(),
      value: Math.min(100, value * (1 + swing * (Math.sin(at / 5 + index) * 0.6 + Math.sin(at / 1.7) * 0.4))),
    })),
  }])));
  return [{ deviceId: deviceId(index), series }];
}

export function withFleet(loaded: Fixtures): Fixtures {
  return {
    ...loaded,
    sites: [{ id: SITE, name: 'Anima VPN', subnet: 'fd00:4e49:4d41::/48', wakeRelayDeviceId: null }],
    devices: MACHINES.map(deviceRow),
    checks: MACHINES.map(checkRow),
    sessions: [sessionRow(10, 0, null), sessionRow(6, 1, 'OPERATOR'), sessionRow(6, 2, 'OPERATOR'), sessionRow(2, 3, 'OPERATOR')],
    metrics: MACHINES.flatMap(historyOf),
    extensionsOn: ['projects'],
  };
}

export function mapRows(): Map<string, Row> {
  return new Map(MACHINES.map(({ place: [pinName, pinLatitude, pinLongitude] }, index) => [deviceId(index), { pinName, pinLatitude, pinLongitude }]));
}

export function eventsNow(now: Date): Row[] {
  const lines = [
    ['INFO', 'SESSION', 10, 'The operator closed the SSH session.'],
    ['ERROR', 'CHECK', 0, 'Daemon report went down: no push received'],
    ['WARNING', 'METRICS', 2, 'Disk use is over 85 %'],
    ['INFO', 'DEVICE', 5, 'The daemon was updated'],
  ] as const;
  return lines.map(([severity, source, index, message], order) => ({
    id: idOf(order, 8120), at: new Date(now.getTime() - order * 240_000).toISOString(), severity, source, deviceId: deviceId(index), deviceName: MACHINES[index]?.name, message,
  }));
}

/** A batch of each device that reports, with a small drift, so that motion and changing digits can be judged. */
export function batches(drift: () => number): Row[] {
  return MACHINES.flatMap((machine, index) => {
    const readings = readingsOf(machine);
    if (readings === null) return [];
    const cpuPercent = Math.min(100, Math.max(0.1, Number(readings.cpuPercent) * (1 + drift() * 0.2)));
    const battery = machine.battery === undefined ? [] : [{ kind: 'BATTERY_PERCENT', label: 'BAT0', value: machine.battery }];
    const bytes = machine.kind === 'hub' ? [{ kind: 'MEMORY_BYTES', label: '', value: HUB_BYTES }] : [];
    return [{ deviceId: deviceId(index), at: readings.at, readings: { ...readings, cpuPercent }, samples: [...battery, ...bytes] }];
  });
}
