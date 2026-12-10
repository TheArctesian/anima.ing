import { composeImages } from '$lib/brands/mark';
import type { CatalogueEntry } from './api';

/** A machine as the Catalogue needs it: the status of the device, and the containers that the hub read on it (a place of Hosting). */
export interface CatalogueMachine {
  readonly id: string;
  readonly name: string;
  /** The status of the device in the hub. */
  readonly state: string;
  readonly status: 'loading' | 'ready' | 'failed';
  /** Why the containers did not load, in the words of the hub. */
  readonly problem: string;
  readonly containers: readonly { readonly name: string; readonly image: string; readonly ports: readonly string[] }[];
}

/**
 * The repository of an image with no registry, tag or digest, and with the `library/` of Docker Hub left out:
 * `lscr.io/linuxserver/jellyfin:latest` is `linuxserver/jellyfin`, `docker.io/library/postgres:16` is `postgres`.
 */
export function repository(image: string): string {
  const path = (image.split('@')[0] ?? '').replace(/:[^/]*$/, '');
  const parts = path.split('/');
  const named = parts.length > 1 && /[.:]|^localhost$/.test(parts[0] ?? '') ? parts.slice(1) : parts;
  return (named[0] === 'library' && named.length === 2 ? named.slice(1) : named).join('/').toLowerCase();
}

/** An image of LinuxServer.io packs the program that its last name says (R-319), so it matches that program's own image. */
function sameProgram(entryImage: string, running: string): boolean {
  if (entryImage === running) return true;
  const [owner, program] = entryImage.split('/');
  return owner === 'linuxserver' && program !== undefined && running.split('/').at(-1) === program;
}

/**
 * HSE-022: the machines where the program of an entry runs, by the image of its first service, from the containers
 * that the hub read. Until the hub keeps the record of the installs (task H6), this is what runs, not what Anima installed.
 */
export function runsOn(entry: Pick<CatalogueEntry, 'composeFile'>, machines: readonly Pick<CatalogueMachine, 'name' | 'containers'>[]): readonly string[] {
  const first = composeImages(entry.composeFile)[0];
  if (first === undefined) return [];
  const wanted = repository(first);
  return machines.filter((machine) => machine.containers.some((container) => sameProgram(wanted, repository(container.image)))).map((machine) => machine.name);
}

/** A port on the machine: its number and its protocol in lower case. */
interface HostPort {
  readonly port: number;
  readonly protocol: string;
}

/** The ports that a Compose file of the catalogue publishes on the machine, from the long form that each entry uses. */
export function publishedPorts(composeFile: string): readonly HostPort[] {
  const items = composeFile.split(/^\s*-\s+target:/m).slice(1);
  return items.flatMap((item) => {
    const block = item.split(/^\s*-\s/m)[0] ?? '';
    const published = /^\s*published:\s*["']?(\d+)/m.exec(block)?.[1];
    const protocol = /^\s*protocol:\s*["']?(\w+)/m.exec(block)?.[1] ?? 'tcp';
    return published === undefined ? [] : [{ port: Number(published), protocol: protocol.toLowerCase() }];
  });
}

/** The ports of the machine that one container publishes, from the text of Docker: `0.0.0.0:8080->80/tcp` or a range. */
function usedPorts(ports: readonly string[]): readonly HostPort[] {
  return ports.flatMap((text) => {
    const found = /:(\d+)(?:-(\d+))?->[^/]*\/(\w+)/.exec(text);
    if (found === null) return [];
    const first = Number(found[1]);
    const last = found[2] === undefined ? first : Number(found[2]);
    return Array.from({ length: Math.max(last - first + 1, 0) }, (_, at) => ({ port: first + at, protocol: (found[3] ?? 'tcp').toLowerCase() }));
  });
}

/** The fit words of HSE-023, in the manner of the fit of a model in the Library. */
export type FitWord = 'Can run' | 'Port in use' | 'Not read' | 'Offline' | 'Reading';

export interface Fit {
  readonly id: string;
  readonly machine: string;
  readonly word: FitWord;
  /** The reason in words. */
  readonly reason: string;
}

const ORDER: Readonly<Record<FitWord, number>> = { 'Can run': 0, 'Port in use': 1, Reading: 2, 'Not read': 3, Offline: 4 };

function fitOn(wanted: readonly HostPort[], machine: CatalogueMachine): Fit {
  const fit = (word: FitWord, reason: string): Fit => ({ id: machine.id, machine: machine.name, word, reason });
  if (machine.state === 'DOWN') return fit('Offline', 'The machine is offline, so the hub cannot read it.');
  if (machine.status === 'failed') return fit('Not read', machine.problem);
  if (machine.status === 'loading') return fit('Reading', 'The hub is reading the containers of the machine.');
  const clashes = machine.containers.flatMap((container) =>
    usedPorts(container.ports)
      .filter((used) => wanted.some((port) => port.port === used.port && port.protocol === used.protocol))
      .map((used) => `Port ${String(used.port)}/${used.protocol} is in use by the container ${container.name}.`));
  if (clashes.length > 0) return fit('Port in use', [...new Set(clashes)].join(' '));
  return fit('Can run', wanted.length === 0 ? 'The entry publishes no port, and Docker answered.' : 'Docker answered, and no container of the machine uses a port of the entry.');
}

/**
 * HSE-023, task H56: for each machine, whether the entry can run there and the reason in words, from what the hub reads
 * today (the status of the device and the containers with their ports); the machines where it can run come first.
 * Memory, disk and the processor type need data that the entries do not give yet.
 */
export function fits(entry: Pick<CatalogueEntry, 'composeFile'>, machines: readonly CatalogueMachine[]): readonly Fit[] {
  const wanted = publishedPorts(entry.composeFile);
  return machines.map((machine) => fitOn(wanted, machine)).sort((a, b) => ORDER[a.word] - ORDER[b.word] || a.machine.localeCompare(b.machine));
}

/** The machine that Install names: the chosen one, else the first where the entry can run. */
export function installTarget(
  machineFits: readonly Fit[],
  chosen: { readonly id: string; readonly name: string } | null,
): { readonly id: string; readonly name: string } | null {
  if (chosen !== null) return chosen;
  const first = machineFits.find((fit) => fit.word === 'Can run');
  return first === undefined ? null : { id: first.id, name: first.machine };
}
