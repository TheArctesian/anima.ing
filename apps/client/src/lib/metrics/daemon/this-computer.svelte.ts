import type { OlderDaemon, ThisComputerShell } from '$lib/desktop/daemon/shell';
import type { DaemonCalls } from './install.svelte';

export interface PanelDevice {
  readonly id: string;
  readonly host: string;
}

/** The enrolment code goes from the hub straight to the shell; it is never kept in state, shown or copied (MET-019, LOG-007). */
export class ThisComputerInstall {
  offered = $state(false);
  busy = $state(false);
  error = $state<string | null>(null);
  installed = $state(false);
  /** The daemon that the update of this start left older than the app; `undefined` until the shell can tell (HMD-055). */
  older = $state<OlderDaemon | null | undefined>(undefined);

  /** Counts disposals, so an answer that arrives after the panel closed changes nothing. */
  private epoch = 0;

  constructor(
    private readonly calls: Pick<DaemonCalls, 'enrolDaemon'>,
    private readonly shell: ThisComputerShell | null,
    private readonly device: PanelDevice,
    private readonly origin: string,
  ) {}

  async check(): Promise<void> {
    if (this.shell === null) return;
    const epoch = this.epoch;
    const mine = await this.shell.ownsHost(this.device.host);
    if (epoch !== this.epoch || !mine) return;
    const bundled = await this.shell.bundled();
    if (epoch === this.epoch) this.offered = bundled;
  }

  async readOlder(): Promise<void> {
    if (this.shell === null) return;
    const epoch = this.epoch;
    const older = await this.shell.leftOlder();
    if (epoch === this.epoch) this.older = older;
  }

  async install(): Promise<boolean> {
    if (this.shell === null || !this.offered || this.busy) return false;
    const epoch = this.epoch;
    this.busy = true;
    this.error = null;
    this.installed = false;
    const error = await this.installWithFreshCode(this.shell, epoch);
    if (epoch !== this.epoch) return false;
    this.busy = false;
    this.error = error;
    this.installed = error === null;
    if (this.installed && this.older) this.older = null;
    return this.installed;
  }

  /** The only place the code is held: a local of this call, gone when it returns. */
  private async installWithFreshCode(shell: ThisComputerShell, epoch: number): Promise<string | null> {
    const made = await this.calls.enrolDaemon(this.device.id);
    if (epoch !== this.epoch) return null;
    if (!made.ok) return made.error.message;
    const done = await shell.install(made.value.code, this.origin);
    return done.ok ? null : done.message;
  }

  dispose(): void {
    this.epoch += 1;
  }
}
