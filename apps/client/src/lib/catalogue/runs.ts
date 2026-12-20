import { composeImages } from '$lib/brands/mark';
import { readStep, type SetupStep } from '$lib/hosting/readiness/steps';
import type { CatalogueEntry } from './api';
import { dockerPorts, portName, requirements, type Port } from './plan/requirements';

/** A machine as the Catalogue needs it: the status of the device, and the containers that the hub read on it (a place of Hosting). */
export interface CatalogueMachine {
  readonly id: string;
  readonly name: string;
  /** The status of the device in the hub. */
  readonly state: string;
  readonly status: 'loading' | 'ready' | 'failed';
  /** Why the containers did not load, in the words of the hub. */
  readonly problem: string;
  /** The code of that refusal, as Hosting readiness gives it. */
  readonly problemCode?: string;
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

/** The fit words of HSE-023, HOST-060 and HOST-064, in the manner of the fit of a model in the Library. */
export type FitWord = 'Can run' | 'Port in use' | 'Not for this processor' | 'Too little memory' | 'Too little disk' | 'No GPU' | 'Not read' | 'Offline' | 'Reading';

/** HOST-064 (task H315): what the hub says of the images of the file that Install takes and the processor of a machine. */
export interface MachinePlatform {
  readonly code: 'FITS' | 'NOT_FOR_THIS_PROCESSOR' | 'UNKNOWN';
  /** `linux/amd64` or `linux/arm64`; null when the hub has not read the processor. */
  readonly platform?: string | null;
  /** The services whose image has no build for the platform. */
  readonly services: readonly string[];
}

/** HOST-060: what the daemon of a machine last sent of its hardware. */
export interface MachineHardware {
  readonly memoryBytes: number;
  readonly freeDiskBytes: number | null;
  readonly videoMemoryBytes: number | null;
  /** A CUDA or ROCm backend is usable. */
  readonly gpu: boolean;
}

/** The needs of an entry (HOST-058); null when nobody read them. */
export type Needs = CatalogueEntry['needs'];

const MIB = 1024 * 1024;
const GIB = 1024 * MIB;

export interface Fit {
  readonly id: string;
  readonly machine: string;
  readonly word: FitWord;
  /** The reason in words. */
  readonly reason: string;
  /** H224: the H69 setup step of the machine that can correct the reason; null when no setup step can. */
  readonly step: SetupStep | null;
}

const ORDER: Readonly<Record<FitWord, number>> = {
  'Can run': 0, 'Port in use': 1, 'Too little memory': 2, 'Too little disk': 3, 'No GPU': 4, 'Not for this processor': 5, Reading: 6, 'Not read': 7, Offline: 8,
};

/** HOST-060: the first need of the entry that the hardware of the machine does not meet; null when it meets each one. */
function hardwareShort(needs: NonNullable<Needs>, hardware: MachineHardware): { word: FitWord; reason: string } | null {
  if (hardware.memoryBytes < needs.memoryMib * MIB) {
    return { word: 'Too little memory', reason: `The entry needs ${String(needs.memoryMib)} MiB of memory. The machine has ${String(Math.floor(hardware.memoryBytes / MIB))} MiB.` };
  }
  const disk = needs.diskGib;
  if (disk !== null && disk !== undefined && hardware.freeDiskBytes !== null && hardware.freeDiskBytes < disk * GIB) {
    return { word: 'Too little disk', reason: `The entry needs ${String(disk)} GiB of free disk. The machine has ${String(Math.floor(hardware.freeDiskBytes / GIB))} GiB.` };
  }
  if (needs.gpu !== 'REQUIRED') return null;
  if (!hardware.gpu) return { word: 'No GPU', reason: 'The entry needs an NVIDIA or AMD GPU that the machine can use.' };
  const video = needs.gpuMemoryMib;
  if (video !== null && video !== undefined && (hardware.videoMemoryBytes ?? 0) < video * MIB) {
    return { word: 'No GPU', reason: `The entry needs ${String(video)} MiB of video memory. The GPU of the machine has less.` };
  }
  return null;
}

interface Wanted {
  readonly ports: readonly Port[] | undefined;
  readonly needs: Needs;
}

/** What the Can run row adds about what the hub did not read of the machine. */
function unread(needs: Needs, hardware: MachineHardware | undefined, platform: MachinePlatform | undefined): string {
  const notes = [needs && !hardware ? 'The hardware of the machine is not read.' : '', platform?.code === 'UNKNOWN' ? 'The processor of the machine is not read.' : ''];
  return notes.filter((note) => note !== '').map((note) => ` ${note}`).join('');
}

function fitOn(wanted: Wanted, machine: CatalogueMachine, hardware: MachineHardware | undefined, platform: MachinePlatform | undefined): Fit {
  const fit = (word: FitWord, reason: string, step: SetupStep | null = null): Fit => ({ id: machine.id, machine: machine.name, word, reason, step });
  if (machine.state === 'DOWN') return fit('Offline', 'The machine is offline, so the hub cannot read it.');
  if (machine.status === 'failed') return fit('Not read', machine.problem, readStep(machine.problemCode ?? '', machine.id));
  if (machine.status === 'loading') return fit('Reading', 'The hub is reading the containers of the machine.');
  if (platform?.code === 'NOT_FOR_THIS_PROCESSOR') {
    return fit('Not for this processor', `No ${platform.platform ?? 'matching'} build of ${platform.services.join(', ')}.`);
  }
  if (wanted.ports === undefined) return fit('Not read', 'The recipe requirements could not be read.');
  const { overlaps, complete } = dockerPorts(machine.containers, wanted.ports);
  if (overlaps.length > 0) {
    const conflicts = overlaps.map((port) => `Port ${portName(port)} is in use by the container ${port.container}.`);
    return fit('Port in use', conflicts.join(' '));
  }
  if (!complete) return fit('Not read', 'One or more Docker bindings could not be read.');
  const short = wanted.needs && hardware ? hardwareShort(wanted.needs, hardware) : null;
  if (short !== null) return fit(short.word, short.reason);
  const ports = wanted.ports.length === 0 ? 'The entry publishes no port, and Docker answered.' : 'Docker answered, and no container of the machine uses a port of the entry.';
  return fit('Can run', `${ports}${unread(wanted.needs, hardware, platform)}`);
}

/**
 * HSE-023, HOST-060 and HOST-064, tasks H56, H194 and H315: for each machine, whether the entry can run there and the reason
 * in words, from the status of the device, the processor fit of the hub, the containers with their ports and the hardware
 * that its daemon sent; the machines where it can run come first. A machine that sent no hardware, or whose processor the hub
 * has not read, is not refused for it.
 */
export function fits(
  entry: Pick<CatalogueEntry, 'composeFile'> & Partial<Pick<CatalogueEntry, 'needs'>>,
  machines: readonly CatalogueMachine[],
  hardware: ReadonlyMap<string, MachineHardware> = new Map(),
  platforms: ReadonlyMap<string, MachinePlatform> = new Map(),
): readonly Fit[] {
  const wanted: Wanted = { ports: requirements(entry.composeFile)?.publishedPorts, needs: entry.needs ?? null };
  const fitted = machines.map((machine) => fitOn(wanted, machine, hardware.get(machine.id), platforms.get(machine.id)));
  return fitted.sort((a, b) => ORDER[a.word] - ORDER[b.word] || a.machine.localeCompare(b.machine));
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
