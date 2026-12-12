import { parseDocument } from 'yaml';

const PROTOCOLS = ['tcp', 'udp', 'sctp'] as const;
type Protocol = (typeof PROTOCOLS)[number];

export interface Port {
  readonly port: number;
  readonly protocol: Protocol;
}

export interface Requirements {
  readonly publishedPorts: readonly Port[];
  readonly volumes: readonly string[];
  readonly bindMountCount: number;
}

function map(value: unknown): Readonly<Record<string, unknown>> | undefined {
  if (value === null || typeof value !== 'object' || Array.isArray(value)) return undefined;
  return Object.getPrototypeOf(value) === Object.prototype ? value as Readonly<Record<string, unknown>> : undefined;
}

function list(value: unknown): readonly unknown[] | undefined {
  return value === undefined ? [] : Array.isArray(value) ? value : undefined;
}

function protocol(value: unknown): Protocol | undefined {
  return PROTOCOLS.find((item) => item === value);
}

function number(value: unknown): number | undefined {
  if (typeof value !== 'number' && !(typeof value === 'string' && /^\d+$/.test(value))) return undefined;
  const port = Number(value);
  return Number.isInteger(port) && port >= 0 && port <= 65535 ? port : undefined;
}

function published(value: unknown): Port | null | undefined {
  const field = map(value);
  if (field === undefined) return undefined;
  if (field.published === undefined) return null;
  const port = number(field.published);
  const kind = protocol(field.protocol === undefined ? 'tcp' : field.protocol);
  return port === undefined || kind === undefined ? undefined : { port, protocol: kind };
}

export function portName(port: Port): string {
  return `${String(port.port)}/${port.protocol}`;
}

/** A projection of public Catalogue recipes already checked by the Hub. No values are substituted or displayed. */
export function requirements(file: string): Requirements | null {
  if (new TextEncoder().encode(file).length > 256 * 1024) return null;
  const yaml = parseDocument(file);
  if (yaml.errors.length > 0 || yaml.warnings.length > 0) return null;
  let document: Readonly<Record<string, unknown>> | undefined;
  try {
    document = map(yaml.toJS({ maxAliasCount: 0 }));
  } catch {
    return null;
  }
  const services = map(document?.services);
  const volumes = document?.volumes === undefined || document.volumes === null ? {} : map(document.volumes);
  if (services === undefined || volumes === undefined) return null;
  const ports = new Map<string, Port>();
  let bindMountCount = 0;
  for (const entry of Object.values(services)) {
    const service = map(entry);
    const bindings = list(service?.ports);
    const mounts = list(service?.volumes);
    if (service === undefined || bindings === undefined || mounts === undefined) return null;
    for (const binding of bindings) {
      const port = published(binding);
      if (port === undefined) return null;
      if (port !== null) ports.set(portName(port), port);
    }
    for (const mount of mounts) {
      const kind = map(mount)?.type;
      if (kind === 'bind') bindMountCount += 1;
      else if (kind !== 'volume' && kind !== 'tmpfs') return null;
    }
  }
  return {
    publishedPorts: [...ports.values()].sort((a, b) => a.port - b.port || PROTOCOLS.indexOf(a.protocol) - PROTOCOLS.indexOf(b.protocol)),
    volumes: Object.keys(volumes),
    bindMountCount,
  };
}

interface ContainerPorts {
  readonly name: string;
  readonly ports: readonly string[];
}

export interface PortOverlap extends Port {
  readonly container: string;
}

interface DockerPorts {
  readonly overlaps: readonly PortOverlap[];
  readonly complete: boolean;
}

function readBinding(binding: string): { readonly start: number; readonly end: number; readonly protocol: Protocol } | null | undefined {
  if (!binding.includes('->')) return null;
  const matched = /:(\d+)(?:-(\d+))?->[^/]*\/(\w+)$/.exec(binding);
  const start = number(matched?.[1]);
  const end = number(matched?.[2] ?? matched?.[1]);
  const kind = protocol(matched?.[3]);
  return start === undefined || end === undefined || kind === undefined || start > end ? undefined : { start, end, protocol: kind };
}

export function dockerPorts(rows: readonly ContainerPorts[], wanted: readonly Port[]): DockerPorts {
  const overlaps = new Map<string, PortOverlap>();
  let complete = true;
  if (wanted.length === 0) return { overlaps: [], complete };
  for (const row of rows) {
    for (const source of row.ports) {
      const binding = readBinding(source);
      if (binding === undefined) complete = false;
      if (binding == null) continue;
      for (const port of wanted) {
        if (port.protocol === binding.protocol && port.port >= binding.start && port.port <= binding.end) {
          overlaps.set(JSON.stringify([portName(port), row.name]), { ...port, container: row.name });
        }
      }
    }
  }
  return { overlaps: [...overlaps.values()], complete };
}
