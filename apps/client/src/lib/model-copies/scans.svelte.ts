import type { CopyCalls, ModelScan, ScanTarget } from './api';
import { withReasons } from './refusal';

type ScanState = ModelScan['state'] | 'REFUSED' | 'UNAVAILABLE';

interface ScanRun {
  readonly machine: ScanTarget;
  readonly id: string | null;
  readonly state: ScanState;
  readonly problem?: string;
}

const READ_LIMIT = 12;
const ENDED = new Set<ScanState>(['DONE', 'FAILED', 'STOPPED', 'REFUSED', 'UNAVAILABLE']);
const pending = (run: ScanRun) => run.id !== null && !ENDED.has(run.state);

export const SCAN_LABEL: Readonly<Record<ScanState, string>> = {
  QUEUED: 'Queued',
  CLAIMED: 'Claimed',
  PREPARING: 'Preparing',
  RUNNING: 'Scanning',
  FINISHING: 'Finishing',
  DONE: 'Complete',
  FAILED: 'Failed',
  STOPPED: 'Stopped',
  REFUSED: 'Refused',
  UNAVAILABLE: 'Status unavailable',
};

/** Tracks only the model report jobs returned by Find models. */
export class ModelScans {
  targets = $state.raw<readonly ScanTarget[]>([]);
  selected = $state('');
  runs = $state.raw<readonly ScanRun[]>([]);
  choosing = $state(false);
  starting = $state(false);
  problem = $state('');
  paused = $state(false);
  #reads = 0;
  #reading = false;

  constructor(private readonly calls: Pick<CopyCalls, 'scanTargets' | 'find' | 'scan'>, private readonly refresh: () => Promise<void>) {}

  get tracking(): boolean {
    return !this.paused && this.runs.some(pending);
  }

  async loadTargets(): Promise<void> {
    this.choosing = true;
    const result = await this.calls.scanTargets();
    if (result.ok) {
      this.targets = result.value;
      this.problem = '';
      if (!this.targets.some((machine) => machine.id === this.selected)) this.selected = '';
    } else this.problem = result.error.message;
    this.choosing = false;
  }

  async start(): Promise<void> {
    if (this.starting || this.tracking || this.paused) return;
    const machines = this.targets.filter((machine) => this.selected === '' || machine.id === this.selected);
    this.starting = true;
    this.#reads = 0;
    this.runs = await Promise.all(machines.map(async (machine): Promise<ScanRun> => {
      const result = withReasons(await this.calls.find(machine.id));
      return result.ok
        ? { machine, id: result.value, state: 'QUEUED' }
        : { machine, id: null, state: 'REFUSED', problem: result.error.message };
    }));
    this.starting = false;
  }

  async read(): Promise<void> {
    if (!this.tracking || this.#reading) return;
    this.#reading = true;
    this.#reads += 1;
    try {
      const before = this.runs;
      const after = await Promise.all(before.map((run) => this.#readRun(run)));
      if (after.some((run, index) => run.state === 'DONE' && before[index]?.state !== 'DONE')) await this.refresh();
      this.runs = after;
      this.paused = this.#reads >= READ_LIMIT && after.some(pending);
    } finally {
      this.#reading = false;
    }
  }

  resume(): void {
    this.#reads = 0;
    this.paused = false;
    void this.read();
  }

  async #readRun(run: ScanRun): Promise<ScanRun> {
    if (run.id === null || !pending(run)) return run;
    const result = await this.calls.scan(run.id);
    if (!result.ok) return { ...run, problem: result.error.message };
    return { machine: run.machine, id: run.id, state: result.value?.state ?? 'UNAVAILABLE' };
  }
}
